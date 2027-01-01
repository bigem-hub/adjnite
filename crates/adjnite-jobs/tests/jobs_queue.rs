use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use adjnite_jobs::{
    builtin_registry, JobQueue, JobRegistry, JobStatus, NewJob, Worker, WorkerConfig,
};
use serde_json::json;
use sqlx::postgres::PgPoolOptions;
use uuid::Uuid;

async fn test_pool() -> sqlx::PgPool {
    let url = std::env::var("ADJNITE_DATABASE_URL")
        .or_else(|_| std::env::var("DATABASE_URL"))
        .unwrap_or_else(|_| {
            "postgres://adjnite:replace-with-local-dev-password@127.0.0.1:5432/adjnite".into()
        });
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&url)
        .await
        .expect("connect test db");
    // Ensure migration 0002 objects exist (idempotent).
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS jobs (
          id uuid PRIMARY KEY,
          job_type text NOT NULL,
          payload jsonb NOT NULL DEFAULT '{}'::jsonb,
          status job_status NOT NULL DEFAULT 'queued',
          attempts integer NOT NULL DEFAULT 0,
          max_attempts integer NOT NULL DEFAULT 5,
          run_at timestamptz NOT NULL DEFAULT now(),
          locked_until timestamptz,
          locked_by text,
          idempotency_key text,
          owner_user_id uuid,
          last_error text,
          created_at timestamptz NOT NULL DEFAULT now(),
          updated_at timestamptz NOT NULL DEFAULT now()
        )"#,
    )
    .execute(&pool)
    .await
    .ok();
    sqlx::query("CREATE UNIQUE INDEX IF NOT EXISTS jobs_type_idempotency_key_uidx ON jobs (job_type, idempotency_key) WHERE idempotency_key IS NOT NULL")
        .execute(&pool).await.ok();
    sqlx::query("CREATE INDEX IF NOT EXISTS jobs_claim_idx ON jobs (status, run_at, created_at) WHERE status = 'queued'")
        .execute(&pool).await.ok();
    sqlx::query("CREATE INDEX IF NOT EXISTS jobs_locked_until_idx ON jobs (locked_until) WHERE status = 'running'")
        .execute(&pool).await.ok();
    // Isolate tests: clear queue (tests run serially via --test-threads=1).
    sqlx::query("DELETE FROM jobs")
        .execute(&pool)
        .await
        .unwrap();
    pool
}

async fn cleanup_job(pool: &sqlx::PgPool, id: Uuid) {
    let _ = sqlx::query("DELETE FROM jobs WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await;
}

#[tokio::test]
async fn idempotent_enqueue_returns_existing_job() {
    let pool = test_pool().await;
    let q = JobQueue::new(pool.clone());
    let key = format!("idem-{}", Uuid::new_v4());
    let j1 = q
        .enqueue(NewJob::new("echo", json!({"a":1})).with_idempotency_key(key.clone()))
        .await
        .unwrap();
    let j2 = q
        .enqueue(NewJob::new("echo", json!({"a":2})).with_idempotency_key(key.clone()))
        .await
        .unwrap();
    assert_eq!(j1.id, j2.id, "same idempotency key must return same job");
    assert_eq!(j1.job_type, "echo");
    cleanup_job(&pool, j1.id).await;
}

#[tokio::test]
async fn two_workers_do_not_run_same_job() {
    let pool = test_pool().await;
    let q = JobQueue::new(pool.clone());

    // create 20 jobs
    let mut ids = Vec::new();
    for i in 0..20 {
        let j = q
            .enqueue(NewJob::new("echo", json!({"i": i})))
            .await
            .unwrap();
        ids.push(j.id);
    }

    let counter = Arc::new(AtomicUsize::new(0));
    let seen = Arc::new(tokio::sync::Mutex::new(Vec::<Uuid>::new()));

    let make_registry = |counter: Arc<AtomicUsize>, seen: Arc<tokio::sync::Mutex<Vec<Uuid>>>| {
        JobRegistry::new().register("echo", move |ctx: adjnite_jobs::JobContext| {
            let counter = counter.clone();
            let seen = seen.clone();
            async move {
                counter.fetch_add(1, Ordering::SeqCst);
                seen.lock().await.push(ctx.job.id);
                tokio::time::sleep(Duration::from_millis(30)).await;
                Ok(())
            }
        })
    };

    let w1 = Worker::new(
        q.clone(),
        make_registry(counter.clone(), seen.clone()),
        WorkerConfig {
            worker_id: "w1".into(),
            poll_interval: Duration::from_millis(20),
            visibility_timeout: Duration::from_secs(30),
            batch_size: 5,
        },
    );
    let w2 = Worker::new(
        q.clone(),
        make_registry(counter.clone(), seen.clone()),
        WorkerConfig {
            worker_id: "w2".into(),
            poll_interval: Duration::from_millis(20),
            visibility_timeout: Duration::from_secs(30),
            batch_size: 5,
        },
    );

    let s1 = w1.shutdown_handle();
    let s2 = w2.shutdown_handle();
    let h1 = tokio::spawn(async move { w1.run().await });
    let h2 = tokio::spawn(async move { w2.run().await });

    // wait until all done or timeout
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    loop {
        let done = q.metrics().await.unwrap();
        if done.succeeded >= 20 {
            break;
        }
        if tokio::time::Instant::now() > deadline {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    s1.store(true, Ordering::SeqCst);
    s2.store(true, Ordering::SeqCst);
    let _ = h1.await;
    let _ = h2.await;

    let seen_list = seen.lock().await.clone();
    let mut uniq = seen_list.clone();
    uniq.sort();
    uniq.dedup();
    assert_eq!(
        uniq.len(),
        seen_list.len(),
        "no job should be processed twice: {:?}",
        seen_list
    );

    // all our jobs succeeded
    for id in &ids {
        let j = q.get(*id).await.unwrap();
        assert_eq!(j.status, JobStatus::Succeeded, "job {id} should succeed");
        cleanup_job(&pool, *id).await;
    }
}

#[tokio::test]
async fn crash_recovery_via_lock_expiry() {
    let pool = test_pool().await;
    let q = JobQueue::new(pool.clone());
    let job = q
        .enqueue(NewJob::new("echo", json!({"x":1})))
        .await
        .unwrap();

    // Simulate a crashed worker: claim-like state (running, locked_until in the past).
    sqlx::query("UPDATE jobs SET status='running', attempts=1, locked_until=now() - interval '10 seconds', locked_by='crashed-worker', updated_at=now() WHERE id=$1")
        .bind(job.id)
        .execute(&pool)
        .await
        .unwrap();

    // New worker should reclaim and complete it.
    let worker = Worker::new(
        q.clone(),
        builtin_registry(),
        WorkerConfig {
            worker_id: "recoverer".into(),
            poll_interval: Duration::from_millis(20),
            visibility_timeout: Duration::from_secs(5),
            batch_size: 10,
        },
    );
    let shutdown = worker.shutdown_handle();
    let handle = tokio::spawn(async move { worker.run().await });

    let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
    loop {
        let j = q.get(job.id).await.unwrap();
        if j.status == JobStatus::Succeeded {
            break;
        }
        if tokio::time::Instant::now() > deadline {
            panic!("job was not recovered in time; status={:?}", j.status);
        }
        tokio::time::sleep(Duration::from_millis(30)).await;
    }
    shutdown.store(true, Ordering::SeqCst);
    let _ = handle.await;
    let j = q.get(job.id).await.unwrap();
    assert_eq!(j.status, JobStatus::Succeeded);
    assert!(
        j.attempts >= 2,
        "reclaimed job should have incremented attempts"
    );
    cleanup_job(&pool, job.id).await;
}

#[tokio::test]
async fn retry_backoff_then_dead_letter_after_max_attempts() {
    let pool = test_pool().await;
    let q = JobQueue::new(pool.clone());
    let job = q
        .enqueue(NewJob::new("fail_n_times", json!({"fail_times": 99})).with_max_attempts(3))
        .await
        .unwrap();

    let worker = Worker::new(
        q.clone(),
        builtin_registry(),
        WorkerConfig {
            worker_id: "failer".into(),
            poll_interval: Duration::from_millis(20),
            visibility_timeout: Duration::from_secs(5),
            batch_size: 10,
        },
    );
    let shutdown = worker.shutdown_handle();
    let handle = tokio::spawn(async move { worker.run().await });

    let deadline = tokio::time::Instant::now() + Duration::from_secs(20);
    loop {
        let j = q.get(job.id).await.unwrap();
        if j.status == JobStatus::Dead || j.status == JobStatus::DeadLetter {
            break;
        }
        if tokio::time::Instant::now() > deadline {
            panic!(
                "job did not dead-letter in time; status={:?} attempts={}",
                j.status, j.attempts
            );
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    shutdown.store(true, Ordering::SeqCst);
    let _ = handle.await;

    let j = q.get(job.id).await.unwrap();
    assert!(matches!(j.status, JobStatus::Dead | JobStatus::DeadLetter));
    assert_eq!(j.attempts, 3);
    assert!(j
        .last_error
        .as_deref()
        .unwrap_or("")
        .contains("intentional failure"));
    cleanup_job(&pool, job.id).await;
}

#[tokio::test]
async fn backoff_delay_is_bounded_and_varies() {
    let d1 = adjnite_jobs::backoff_delay(1);
    let d2 = adjnite_jobs::backoff_delay(2);
    let d3 = adjnite_jobs::backoff_delay(5);
    assert!(d1 >= Duration::from_millis(500));
    assert!(d1 <= Duration::from_millis(1000));
    assert!(d2 <= Duration::from_millis(2000));
    assert!(d3 <= Duration::from_millis(5 * 60 * 1000));
}

#[tokio::test]
async fn dead_letter_can_be_requeued() {
    let pool = test_pool().await;
    let q = JobQueue::new(pool.clone());
    let job = q
        .enqueue(NewJob::new("echo", json!({"r":1})).with_max_attempts(1))
        .await
        .unwrap();
    // force to dead
    sqlx::query("UPDATE jobs SET status='dead', attempts=1, last_error='boom', locked_until=NULL, locked_by=NULL WHERE id=$1")
        .bind(job.id).execute(&pool).await.unwrap();

    let listed = q.list_dead(100).await.unwrap();
    assert!(listed.iter().any(|j| j.id == job.id));

    let requeued = q.requeue_dead(job.id).await.unwrap();
    assert_eq!(requeued.status, JobStatus::Queued);
    assert_eq!(requeued.attempts, 0);
    assert!(requeued.last_error.is_none());

    // worker should now process it
    let worker = Worker::new(
        q.clone(),
        builtin_registry(),
        WorkerConfig {
            worker_id: "rq".into(),
            poll_interval: Duration::from_millis(20),
            visibility_timeout: Duration::from_secs(5),
            batch_size: 10,
        },
    );
    let shutdown = worker.shutdown_handle();
    let handle = tokio::spawn(async move { worker.run().await });
    let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
    loop {
        let j = q.get(job.id).await.unwrap();
        if j.status == JobStatus::Succeeded {
            break;
        }
        if tokio::time::Instant::now() > deadline {
            panic!("not reprocessed");
        }
        tokio::time::sleep(Duration::from_millis(30)).await;
    }
    shutdown.store(true, Ordering::SeqCst);
    let _ = handle.await;
    cleanup_job(&pool, job.id).await;
}

#[tokio::test]
async fn graceful_shutdown_stops_claiming_new_jobs() {
    let pool = test_pool().await;
    let q = JobQueue::new(pool.clone());

    // One slow job + one queued job that should NOT be claimed after shutdown.
    let slow = q
        .enqueue(NewJob::new("sleep", json!({"ms": 800})))
        .await
        .unwrap();
    let after = q
        .enqueue(NewJob::new("echo", json!({"after": true})))
        .await
        .unwrap();

    let worker = Worker::new(
        q.clone(),
        builtin_registry(),
        WorkerConfig {
            worker_id: "grace".into(),
            poll_interval: Duration::from_millis(10),
            visibility_timeout: Duration::from_secs(5),
            batch_size: 1,
        },
    );
    let shutdown = worker.shutdown_handle();
    let notify = worker.notify_handle();
    let handle = tokio::spawn(async move { worker.run().await });

    // wait for slow job to start
    let deadline = tokio::time::Instant::now() + Duration::from_secs(3);
    loop {
        let j = q.get(slow.id).await.unwrap();
        if j.status == JobStatus::Running || j.status == JobStatus::Succeeded {
            break;
        }
        if tokio::time::Instant::now() > deadline {
            panic!("slow job never started");
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    // request shutdown while slow job is in flight
    shutdown.store(true, Ordering::SeqCst);
    notify.notify_waiters();

    // wait for worker loop to exit
    let _ = tokio::time::timeout(Duration::from_secs(5), handle)
        .await
        .expect("worker should exit")
        .expect("join");

    let slow_after = q.get(slow.id).await.unwrap();
    assert_eq!(
        slow_after.status,
        JobStatus::Succeeded,
        "in-flight job should finish"
    );

    let after_job = q.get(after.id).await.unwrap();
    assert_eq!(
        after_job.status,
        JobStatus::Queued,
        "new jobs must not be claimed after shutdown"
    );

    cleanup_job(&pool, slow.id).await;
    cleanup_job(&pool, after.id).await;
}
