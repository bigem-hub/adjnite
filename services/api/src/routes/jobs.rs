use std::convert::Infallible;
use std::time::Duration;

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::Json;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use adjnite_jobs::{Job, JobQueue};

use crate::app::AppState;
use crate::error::ApiError;

#[derive(Serialize)]
pub struct JobView {
    pub id: Uuid,
    #[serde(rename = "type")]
    pub job_type: String,
    pub status: String,
    pub attempts: i32,
    pub max_attempts: i32,
    pub run_at: String,
    pub locked_until: Option<String>,
    pub last_error: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl From<Job> for JobView {
    fn from(j: Job) -> Self {
        Self {
            id: j.id,
            job_type: j.job_type,
            status: j.status.as_str().to_string(),
            attempts: j.attempts,
            max_attempts: j.max_attempts,
            run_at: j.run_at.to_rfc3339(),
            locked_until: j.locked_until.map(|t| t.to_rfc3339()),
            last_error: j.last_error,
            created_at: j.created_at.to_rfc3339(),
            updated_at: j.updated_at.to_rfc3339(),
        }
    }
}

/// Temporary auth seam until Task 4 (real auth).
/// - If job has owner_user_id: require `X-Adjnite-User-Id` header to match.
/// - If job has no owner: require `X-Adjnite-Admin-Token` matching ADJNITE_ADMIN_TOKEN (when set).
/// This is explicit and replaced by real session/JWT auth in Task 4.
fn authorize_job_access(headers: &HeaderMap, job: &Job) -> Result<(), ApiError> {
    if let Some(owner) = job.owner_user_id {
        let user = headers
            .get("x-adjnite-user-id")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| Uuid::parse_str(v).ok());
        match user {
            Some(u) if u == owner => Ok(()),
            Some(_) => Err(ApiError::forbidden("job does not belong to this user")),
            None => Err(ApiError::unauthorized(
                "missing X-Adjnite-User-Id (temporary auth seam; replaced by Task 4 auth)",
            )),
        }
    } else {
        let expected = std::env::var("ADJNITE_ADMIN_TOKEN").unwrap_or_default();
        if expected.is_empty() {
            // No admin token configured: allow only in local env to avoid accidental exposure.
            let env = std::env::var("ADJNITE_ENV").unwrap_or_else(|_| "local".into());
            if env == "local" {
                return Ok(());
            }
            return Err(ApiError::forbidden(
                "admin token required for ownerless jobs",
            ));
        }
        let got = headers
            .get("x-adjnite-admin-token")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        if got == expected {
            Ok(())
        } else {
            Err(ApiError::forbidden("invalid admin token"))
        }
    }
}

fn require_db(state: &AppState) -> Result<&JobQueue, ApiError> {
    state
        .jobs
        .as_ref()
        .ok_or_else(|| ApiError::unavailable("job queue unavailable (database not connected)"))
}

pub async fn get_job(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<JobView>, ApiError> {
    let q = require_db(&state)?;
    let job = q.get(id).await.map_err(|e| match e {
        adjnite_jobs::JobError::NotFound(_) => ApiError::not_found("job not found"),
        other => ApiError::internal(other.to_string()),
    })?;
    authorize_job_access(&headers, &job)?;
    Ok(Json(job.into()))
}

pub async fn list_dead_jobs(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<JobView>>, ApiError> {
    // Admin-only (ownerless listing).
    let env = std::env::var("ADJNITE_ENV").unwrap_or_else(|_| "local".into());
    let expected = std::env::var("ADJNITE_ADMIN_TOKEN").unwrap_or_default();
    if !(env == "local" && expected.is_empty()) {
        let got = headers
            .get("x-adjnite-admin-token")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        if expected.is_empty() || got != expected {
            return Err(ApiError::forbidden("admin token required"));
        }
    }
    let q = require_db(&state)?;
    let jobs = q
        .list_dead(100)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;
    Ok(Json(jobs.into_iter().map(Into::into).collect()))
}

pub async fn requeue_dead_job(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<JobView>, ApiError> {
    let env = std::env::var("ADJNITE_ENV").unwrap_or_else(|_| "local".into());
    let expected = std::env::var("ADJNITE_ADMIN_TOKEN").unwrap_or_default();
    if !(env == "local" && expected.is_empty()) {
        let got = headers
            .get("x-adjnite-admin-token")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        if expected.is_empty() || got != expected {
            return Err(ApiError::forbidden("admin token required"));
        }
    }
    let q = require_db(&state)?;
    let job = q.requeue_dead(id).await.map_err(|e| match e {
        adjnite_jobs::JobError::NotFound(_) => ApiError::not_found("dead job not found"),
        other => ApiError::internal(other.to_string()),
    })?;
    Ok(Json(job.into()))
}

#[derive(Serialize)]
struct JobEventPayload {
    id: Uuid,
    status: String,
    attempts: i32,
    max_attempts: i32,
    last_error: Option<String>,
    updated_at: String,
}

pub async fn job_events(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Sse<impl tokio_stream::Stream<Item = Result<Event, Infallible>>>, ApiError> {
    let q = require_db(&state)?;
    let job = q.get(id).await.map_err(|e| match e {
        adjnite_jobs::JobError::NotFound(_) => ApiError::not_found("job not found"),
        other => ApiError::internal(other.to_string()),
    })?;
    authorize_job_access(&headers, &job)?;

    let s = async_stream_like(q.pool().clone(), id);

    Ok(Sse::new(s).keep_alive(
        KeepAlive::new()
            .interval(Duration::from_secs(15))
            .text("keepalive"),
    ))
}

#[derive(Deserialize)]
pub struct EnqueueJobRequest {
    pub job_type: String,
    pub payload: serde_json::Value,
    #[serde(default)]
    pub idempotency_key: Option<String>,
    #[serde(default)]
    pub max_attempts: Option<i32>,
}

pub async fn enqueue_job(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<EnqueueJobRequest>,
) -> Result<(StatusCode, Json<JobView>), ApiError> {
    let q = require_db(&state)?;
    // Temporary auth seam (replaced by Task 4 real auth): prefer user-owned job; otherwise local/admin-token.
    let owner = headers
        .get("x-adjnite-user-id")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| Uuid::parse_str(v).ok());
    if owner.is_none() {
        let env = std::env::var("ADJNITE_ENV").unwrap_or_else(|_| "local".into());
        let expected = std::env::var("ADJNITE_ADMIN_TOKEN").unwrap_or_default();
        if !(env == "local" && expected.is_empty()) {
            let got = headers
                .get("x-adjnite-admin-token")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("");
            if expected.is_empty() || got != expected {
                return Err(ApiError::unauthorized(
                    "missing X-Adjnite-User-Id (or admin token)",
                ));
            }
        }
    }

    let mut job = adjnite_jobs::NewJob::new(req.job_type, req.payload);
    if let Some(k) = req.idempotency_key {
        job = job.with_idempotency_key(k);
    }
    if let Some(m) = req.max_attempts {
        job = job.with_max_attempts(m);
    }
    if let Some(owner) = owner {
        job = job.with_owner(owner);
    }

    let created = q
        .enqueue(job)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;
    Ok((StatusCode::ACCEPTED, Json(created.into())))
}

// Minimal async stream without extra deps (avoid async-stream crate).
fn async_stream_like(
    pool: sqlx::PgPool,
    id: Uuid,
) -> impl tokio_stream::Stream<Item = Result<Event, Infallible>> {
    futures_util_stream(pool, id)
}

fn futures_util_stream(
    pool: sqlx::PgPool,
    id: Uuid,
) -> impl tokio_stream::Stream<Item = Result<Event, Infallible>> {
    let state = (
        pool,
        id,
        None::<String>,
        tokio::time::interval(Duration::from_secs(1)),
        false,
    );
    futures_stream_unfold(state)
}

fn futures_stream_unfold(
    state: (
        sqlx::PgPool,
        Uuid,
        Option<String>,
        tokio::time::Interval,
        bool,
    ),
) -> impl tokio_stream::Stream<Item = Result<Event, Infallible>> {
    use futures_util::stream;
    stream::unfold(state, |(pool, id, last, mut interval, done)| async move {
        if done {
            return None;
        }
        interval.tick().await;
        let rec = sqlx::query_as::<_, adjnite_jobs::Job>(
            "SELECT id, job_type, payload, status, attempts, max_attempts, run_at, locked_until, locked_by, idempotency_key, owner_user_id, last_error, created_at, updated_at FROM jobs WHERE id = $1"
        )
        .bind(id)
        .fetch_optional(&pool)
        .await
        .ok()
        .flatten();
        let Some(job) = rec else {
            let ev = Ok(Event::default()
                .event("error")
                .data("{\"error\":\"job_not_found\"}"));
            return Some((ev, (pool, id, last, interval, true)));
        };
        let key = format!(
            "{}:{}:{}",
            job.status.as_str(),
            job.attempts,
            job.updated_at.to_rfc3339()
        );
        let terminal = job.status.is_terminal();
        if last.as_ref() != Some(&key) {
            let payload = JobEventPayload {
                id: job.id,
                status: job.status.as_str().to_string(),
                attempts: job.attempts,
                max_attempts: job.max_attempts,
                last_error: job.last_error.clone(),
                updated_at: job.updated_at.to_rfc3339(),
            };
            let data = serde_json::to_string(&payload).unwrap_or_else(|_| "{}".into());
            let ev = Ok(Event::default().event("job.status").data(data));
            return Some((ev, (pool, id, Some(key), interval, terminal)));
        }
        if terminal {
            return None;
        }
        // no change: emit keepalive comment as no-op by re-scheduling; easier to just return a keepalive event
        let ev = Ok(Event::default().comment("poll"));
        Some((ev, (pool, id, last, interval, false)))
    })
}
