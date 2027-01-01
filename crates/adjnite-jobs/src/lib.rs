//! Shared durable job queue for adjnite (Postgres SKIP LOCKED).
//!
//! Used by `adjnite-api` (enqueue/status/SSE) and `adjnite-worker` (claim/run).

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{PgPool, Postgres, Row, Transaction};
use thiserror::Error;
use tokio::sync::Notify;
use uuid::Uuid;

pub const DEFAULT_MAX_ATTEMPTS: i32 = 5;
pub const DEFAULT_VISIBILITY_TIMEOUT_SECS: i64 = 60;
pub const DEFAULT_POLL_INTERVAL_MS: u64 = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "job_status", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum JobStatus {
    Queued,
    Running,
    Succeeded,
    Failed,
    Dead,
    #[sqlx(rename = "dead_letter")]
    DeadLetter,
    Cancelled,
}

impl JobStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Running => "running",
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
            Self::Dead | Self::DeadLetter => "dead",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::Succeeded | Self::Dead | Self::DeadLetter | Self::Cancelled
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Job {
    pub id: Uuid,
    pub job_type: String,
    pub payload: Value,
    pub status: JobStatus,
    pub attempts: i32,
    pub max_attempts: i32,
    pub run_at: DateTime<Utc>,
    pub locked_until: Option<DateTime<Utc>>,
    pub locked_by: Option<String>,
    pub idempotency_key: Option<String>,
    pub owner_user_id: Option<Uuid>,
    pub last_error: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct NewJob {
    pub job_type: String,
    pub payload: Value,
    pub max_attempts: i32,
    pub run_at: DateTime<Utc>,
    pub idempotency_key: Option<String>,
    pub owner_user_id: Option<Uuid>,
}

impl NewJob {
    pub fn new(job_type: impl Into<String>, payload: Value) -> Self {
        Self {
            job_type: job_type.into(),
            payload,
            max_attempts: DEFAULT_MAX_ATTEMPTS,
            run_at: Utc::now(),
            idempotency_key: None,
            owner_user_id: None,
        }
    }

    pub fn with_idempotency_key(mut self, key: impl Into<String>) -> Self {
        self.idempotency_key = Some(key.into());
        self
    }

    pub fn with_max_attempts(mut self, n: i32) -> Self {
        self.max_attempts = n.max(1);
        self
    }

    pub fn with_run_at(mut self, at: DateTime<Utc>) -> Self {
        self.run_at = at;
        self
    }

    pub fn with_owner(mut self, owner_user_id: Uuid) -> Self {
        self.owner_user_id = Some(owner_user_id);
        self
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct QueueMetrics {
    pub queued: i64,
    pub running: i64,
    pub failed: i64,
    pub dead: i64,
    pub succeeded: i64,
}

#[derive(Debug, Error)]
pub enum JobError {
    #[error("database error: {0}")]
    Db(#[from] sqlx::Error),
    #[error("job not found: {0}")]
    NotFound(Uuid),
    #[error("invalid job config: {0}")]
    Invalid(String),
}

pub type JobResult<T> = Result<T, JobError>;

pub type JobHandlerFn = Arc<
    dyn Fn(JobContext) -> Pin<Box<dyn Future<Output = Result<(), String>> + Send>> + Send + Sync,
>;

#[derive(Clone, Default)]
pub struct JobRegistry {
    handlers: Arc<HashMap<String, JobHandlerFn>>,
}

impl JobRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register<F, Fut>(mut self, job_type: impl Into<String>, handler: F) -> Self
    where
        F: Fn(JobContext) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<(), String>> + Send + 'static,
    {
        let arc = Arc::make_mut(&mut self.handlers);
        arc.insert(job_type.into(), Arc::new(move |ctx| Box::pin(handler(ctx))));
        self
    }

    pub fn get(&self, job_type: &str) -> Option<JobHandlerFn> {
        self.handlers.get(job_type).cloned()
    }

    pub fn job_types(&self) -> Vec<String> {
        self.handlers.keys().cloned().collect()
    }
}

#[derive(Clone)]
pub struct JobContext {
    pub pool: PgPool,
    pub job: Job,
    pub worker_id: String,
}

#[derive(Clone)]
pub struct JobQueue {
    pool: PgPool,
}

impl JobQueue {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    pub async fn enqueue(&self, new_job: NewJob) -> JobResult<Job> {
        if new_job.max_attempts <= 0 {
            return Err(JobError::Invalid("max_attempts must be > 0".into()));
        }
        let id = Uuid::now_v7();
        let rec = sqlx::query_as::<_, Job>(
            r#"
            INSERT INTO jobs (id, job_type, payload, status, attempts, max_attempts, run_at, idempotency_key, owner_user_id)
            VALUES ($1, $2, $3, 'queued', 0, $4, $5, $6, $7)
            ON CONFLICT (job_type, idempotency_key) WHERE idempotency_key IS NOT NULL
            DO UPDATE SET idempotency_key = jobs.idempotency_key
            RETURNING id, job_type, payload, status, attempts, max_attempts, run_at, locked_until, locked_by, idempotency_key, owner_user_id, last_error, created_at, updated_at
            "#,
        )
        .bind(id)
        .bind(&new_job.job_type)
        .bind(&new_job.payload)
        .bind(new_job.max_attempts)
        .bind(new_job.run_at)
        .bind(&new_job.idempotency_key)
        .bind(new_job.owner_user_id)
        .fetch_one(&self.pool)
        .await?;
        Ok(rec)
    }

    pub async fn enqueue_tx(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        new_job: NewJob,
    ) -> JobResult<Job> {
        if new_job.max_attempts <= 0 {
            return Err(JobError::Invalid("max_attempts must be > 0".into()));
        }
        let id = Uuid::now_v7();
        let rec = sqlx::query_as::<_, Job>(
            r#"
            INSERT INTO jobs (id, job_type, payload, status, attempts, max_attempts, run_at, idempotency_key, owner_user_id)
            VALUES ($1, $2, $3, 'queued', 0, $4, $5, $6, $7)
            ON CONFLICT (job_type, idempotency_key) WHERE idempotency_key IS NOT NULL
            DO UPDATE SET idempotency_key = jobs.idempotency_key
            RETURNING id, job_type, payload, status, attempts, max_attempts, run_at, locked_until, locked_by, idempotency_key, owner_user_id, last_error, created_at, updated_at
            "#,
        )
        .bind(id)
        .bind(&new_job.job_type)
        .bind(&new_job.payload)
        .bind(new_job.max_attempts)
        .bind(new_job.run_at)
        .bind(&new_job.idempotency_key)
        .bind(new_job.owner_user_id)
        .fetch_one(&mut **tx)
        .await?;
        Ok(rec)
    }

    pub async fn get(&self, id: Uuid) -> JobResult<Job> {
        let rec = sqlx::query_as::<_, Job>(
            r#"SELECT id, job_type, payload, status, attempts, max_attempts, run_at, locked_until, locked_by, idempotency_key, owner_user_id, last_error, created_at, updated_at
               FROM jobs WHERE id = $1"#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        rec.ok_or(JobError::NotFound(id))
    }

    pub async fn list_dead(&self, limit: i64) -> JobResult<Vec<Job>> {
        let recs = sqlx::query_as::<_, Job>(
            r#"SELECT id, job_type, payload, status, attempts, max_attempts, run_at, locked_until, locked_by, idempotency_key, owner_user_id, last_error, created_at, updated_at
               FROM jobs WHERE status IN ('dead', 'dead_letter') ORDER BY updated_at DESC LIMIT $1"#,
        )
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        Ok(recs)
    }

    pub async fn requeue_dead(&self, id: Uuid) -> JobResult<Job> {
        let rec = sqlx::query_as::<_, Job>(
            r#"
            UPDATE jobs
            SET status = 'queued', run_at = now(), attempts = 0, locked_until = NULL, locked_by = NULL,
                last_error = NULL, updated_at = now()
            WHERE id = $1 AND status IN ('dead', 'dead_letter')
            RETURNING id, job_type, payload, status, attempts, max_attempts, run_at, locked_until, locked_by, idempotency_key, owner_user_id, last_error, created_at, updated_at
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        rec.ok_or(JobError::NotFound(id))
    }

    pub async fn metrics(&self) -> JobResult<QueueMetrics> {
        let row = sqlx::query(
            r#"
            SELECT
              COUNT(*) FILTER (WHERE status = 'queued') AS queued,
              COUNT(*) FILTER (WHERE status = 'running') AS running,
              COUNT(*) FILTER (WHERE status = 'failed') AS failed,
              COUNT(*) FILTER (WHERE status IN ('dead', 'dead_letter')) AS dead,
              COUNT(*) FILTER (WHERE status = 'succeeded') AS succeeded
            FROM jobs
            "#,
        )
        .fetch_one(&self.pool)
        .await?;
        Ok(QueueMetrics {
            queued: row.get("queued"),
            running: row.get("running"),
            failed: row.get("failed"),
            dead: row.get("dead"),
            succeeded: row.get("succeeded"),
        })
    }
}

pub fn backoff_delay(attempts: i32) -> Duration {
    // attempts is number of failures so far (1-based after first failure)
    let base_ms: u64 = 1000;
    let exp = attempts.saturating_sub(1).min(10) as u32;
    let max_ms = base_ms
        .saturating_mul(2u64.saturating_pow(exp))
        .min(5 * 60 * 1000);
    let jitter = (Uuid::new_v4().as_u128() as u64) % (max_ms / 4 + 1);
    Duration::from_millis(max_ms.saturating_sub(jitter))
}

#[derive(Clone)]
pub struct WorkerConfig {
    pub worker_id: String,
    pub poll_interval: Duration,
    pub visibility_timeout: Duration,
    pub batch_size: i64,
}

impl Default for WorkerConfig {
    fn default() -> Self {
        Self {
            worker_id: format!("worker-{}", Uuid::new_v4()),
            poll_interval: Duration::from_millis(DEFAULT_POLL_INTERVAL_MS),
            visibility_timeout: Duration::from_secs(DEFAULT_VISIBILITY_TIMEOUT_SECS as u64),
            batch_size: 10,
        }
    }
}

pub struct Worker {
    queue: JobQueue,
    registry: JobRegistry,
    config: WorkerConfig,
    shutdown: Arc<AtomicBool>,
    notify: Arc<Notify>,
}

impl Worker {
    pub fn new(queue: JobQueue, registry: JobRegistry, config: WorkerConfig) -> Self {
        Self {
            queue,
            registry,
            config,
            shutdown: Arc::new(AtomicBool::new(false)),
            notify: Arc::new(Notify::new()),
        }
    }

    pub fn shutdown_handle(&self) -> Arc<AtomicBool> {
        self.shutdown.clone()
    }

    pub fn notify_handle(&self) -> Arc<Notify> {
        self.notify.clone()
    }

    pub async fn run(&self) {
        tracing::info!(worker_id = %self.config.worker_id, "adjnite worker loop started");
        loop {
            if self.shutdown.load(Ordering::SeqCst) {
                tracing::info!(worker_id = %self.config.worker_id, "worker shutdown requested; exiting loop");
                break;
            }

            let claimed = match self.claim_batch().await {
                Ok(jobs) => jobs,
                Err(e) => {
                    tracing::error!(error = %e, "job claim failed");
                    tokio::time::sleep(self.config.poll_interval).await;
                    continue;
                }
            };

            if claimed.is_empty() {
                tokio::select! {
                    _ = tokio::time::sleep(self.config.poll_interval) => {}
                    _ = self.notify.notified() => {}
                }
                continue;
            }

            for job in claimed {
                if self.shutdown.load(Ordering::SeqCst) {
                    let _ = self.release_job(job.id).await;
                    continue;
                }
                self.process_job(job).await;
            }
        }
        tracing::info!(worker_id = %self.config.worker_id, "adjnite worker loop stopped");
    }

    pub async fn claim_batch(&self) -> JobResult<Vec<Job>> {
        let mut tx = self.queue.pool.begin().await?;
        let rows = sqlx::query_as::<_, Job>(
            r#"
            WITH picked AS (
                SELECT id FROM jobs
                WHERE (status = 'queued' AND run_at <= now())
                   OR (status = 'running' AND locked_until < now())
                ORDER BY run_at, created_at
                FOR UPDATE SKIP LOCKED
                LIMIT $1
            )
            UPDATE jobs j
            SET status = 'running',
                attempts = j.attempts + 1,
                locked_until = now() + make_interval(secs => $2::double precision),
                locked_by = $3,
                updated_at = now()
            FROM picked
            WHERE j.id = picked.id
            RETURNING j.id, j.job_type, j.payload, j.status, j.attempts, j.max_attempts, j.run_at, j.locked_until, j.locked_by, j.idempotency_key, j.owner_user_id, j.last_error, j.created_at, j.updated_at
            "#,
        )
        .bind(self.config.batch_size)
        .bind(self.config.visibility_timeout.as_secs() as f64)
        .bind(&self.config.worker_id)
        .fetch_all(&mut *tx)
        .await?;
        tx.commit().await?;
        if !rows.is_empty() {
            tracing::info!(count = rows.len(), worker_id = %self.config.worker_id, "claimed jobs");
        }
        Ok(rows)
    }

    async fn process_job(&self, job: Job) {
        let job_id = job.id;
        let job_type = job.job_type.clone();
        let Some(handler) = self.registry.get(&job.job_type) else {
            let msg = format!("no handler registered for job type '{}'", job.job_type);
            let _ = self.fail_job(&job, &msg).await;
            return;
        };

        let ctx = JobContext {
            pool: self.queue.pool.clone(),
            job: job.clone(),
            worker_id: self.config.worker_id.clone(),
        };

        // Heartbeat: extend lock periodically while handler runs.
        let hb_pool = self.queue.pool.clone();
        let hb_worker = self.config.worker_id.clone();
        let hb_timeout = self.config.visibility_timeout;
        let (hb_stop_tx, mut hb_stop_rx) = tokio::sync::oneshot::channel::<()>();
        let heartbeat = tokio::spawn(async move {
            let interval = (hb_timeout / 3).max(Duration::from_millis(200));
            loop {
                tokio::select! {
                    _ = tokio::time::sleep(interval) => {}
                    _ = &mut hb_stop_rx => { break; }
                }
                if hb_stop_rx.try_recv().is_ok() {
                    break;
                }
                let _ = sqlx::query(
                    "UPDATE jobs SET locked_until = now() + make_interval(secs => $1::double precision), updated_at = now() WHERE id = $2 AND status = 'running' AND locked_by = $3",
                )
                .bind(hb_timeout.as_secs() as f64)
                .bind(job_id)
                .bind(&hb_worker)
                .execute(&hb_pool)
                .await;
            }
        });

        let result = handler(ctx).await;
        let _ = hb_stop_tx.send(());
        let _ = heartbeat.await;

        match result {
            Ok(()) => {
                if let Err(e) = self.complete_job(job_id).await {
                    tracing::error!(job_id = %job_id, error = %e, "failed to mark job succeeded");
                } else {
                    tracing::info!(job_id = %job_id, job_type = %job_type, "job succeeded");
                }
            }
            Err(err) => {
                if let Err(e) = self.fail_job(&job, &err).await {
                    tracing::error!(job_id = %job_id, error = %e, "failed to mark job failed");
                } else {
                    tracing::warn!(job_id = %job_id, job_type = %job_type, error = %err, "job failed");
                }
            }
        }
    }

    async fn complete_job(&self, id: Uuid) -> JobResult<()> {
        let n = sqlx::query(
            "UPDATE jobs SET status='succeeded', locked_until=NULL, locked_by=NULL, last_error=NULL, updated_at=now() WHERE id=$1 AND status='running'",
        )
        .bind(id)
        .execute(&self.queue.pool)
        .await?
        .rows_affected();
        if n == 0 {
            return Err(JobError::NotFound(id));
        }
        Ok(())
    }

    async fn fail_job(&self, job: &Job, err: &str) -> JobResult<()> {
        let dead = job.attempts >= job.max_attempts;
        if dead {
            sqlx::query(
                "UPDATE jobs SET status='dead', locked_until=NULL, locked_by=NULL, last_error=$2, updated_at=now() WHERE id=$1",
            )
            .bind(job.id)
            .bind(err)
            .execute(&self.queue.pool)
            .await?;
        } else {
            let delay = backoff_delay(job.attempts);
            let run_at = Utc::now()
                + chrono::Duration::from_std(delay)
                    .unwrap_or_else(|_| chrono::Duration::seconds(5));
            sqlx::query(
                "UPDATE jobs SET status='queued', run_at=$2, locked_until=NULL, locked_by=NULL, last_error=$3, updated_at=now() WHERE id=$1",
            )
            .bind(job.id)
            .bind(run_at)
            .bind(err)
            .execute(&self.queue.pool)
            .await?;
        }
        Ok(())
    }

    async fn release_job(&self, id: Uuid) -> JobResult<()> {
        // Release without consuming an attempt (graceful shutdown).
        sqlx::query(
            "UPDATE jobs SET status='queued', locked_until=NULL, locked_by=NULL, run_at=now(), attempts = GREATEST(attempts - 1, 0), updated_at=now() WHERE id=$1 AND status='running'",
        )
        .bind(id)
        .execute(&self.queue.pool)
        .await?;
        Ok(())
    }

    pub async fn run_until_shutdown(&self) {
        let shutdown = self.shutdown.clone();
        let notify = self.notify.clone();
        let mut sigterm =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).ok();
        tokio::select! {
            _ = self.run() => {}
            _ = tokio::signal::ctrl_c() => {
                tracing::info!("ctrl-c received");
                shutdown.store(true, Ordering::SeqCst);
                notify.notify_waiters();
            }
            _ = async {
                if let Some(s) = sigterm.as_mut() { s.recv().await; } else { std::future::pending::<()>().await; }
            } => {
                tracing::info!("SIGTERM received");
                shutdown.store(true, Ordering::SeqCst);
                notify.notify_waiters();
            }
        }
        // allow in-flight process_job to finish naturally; loop exits before claiming more
    }
}

/// Built-in handlers useful for tests and smoke checks.
pub fn builtin_registry() -> JobRegistry {
    JobRegistry::new()
        .register("echo", |ctx: JobContext| async move {
            tracing::info!(job_id = %ctx.job.id, payload = %ctx.job.payload, "echo job");
            Ok(())
        })
        .register("fail_n_times", |ctx: JobContext| async move {
            let n = ctx
                .job
                .payload
                .get("fail_times")
                .and_then(|v| v.as_i64())
                .unwrap_or(1);
            if (ctx.job.attempts as i64) <= n {
                Err(format!("intentional failure {}/{}", ctx.job.attempts, n))
            } else {
                Ok(())
            }
        })
        .register("sleep", |ctx: JobContext| async move {
            let ms = ctx
                .job
                .payload
                .get("ms")
                .and_then(|v| v.as_u64())
                .unwrap_or(100);
            tokio::time::sleep(Duration::from_millis(ms)).await;
            Ok(())
        })
}
