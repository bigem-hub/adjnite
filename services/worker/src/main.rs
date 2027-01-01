use std::sync::atomic::Ordering;
use std::time::Duration;

use adjnite_jobs::{builtin_registry, JobQueue, Worker, WorkerConfig};
use sqlx::postgres::PgPoolOptions;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .with(tracing_subscriber::fmt::layer().json())
        .init();

    // Fail fast if key missing (worker uses Groq via the gateway in later phases).
    let groq_key = std::env::var("GROQ_API_KEY").unwrap_or_default();
    if groq_key.trim().is_empty() {
        anyhow::bail!("GROQ_API_KEY is required (server-side only). Set it in .env.");
    }

    let database_url = std::env::var("ADJNITE_DATABASE_URL")
        .or_else(|_| std::env::var("DATABASE_URL"))
        .unwrap_or_default();
    if database_url.trim().is_empty() {
        anyhow::bail!("ADJNITE_DATABASE_URL (or DATABASE_URL) is required for worker");
    }

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    let worker_id = std::env::var("ADJNITE_WORKER_ID")
        .unwrap_or_else(|_| format!("worker-{}", uuid::Uuid::new_v4()));
    let poll_ms: u64 = std::env::var("ADJNITE_WORKER_POLL_MS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(500);
    let visibility_secs: u64 = std::env::var("ADJNITE_WORKER_VISIBILITY_TIMEOUT_SECS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(60);

    let config = WorkerConfig {
        worker_id: worker_id.clone(),
        poll_interval: Duration::from_millis(poll_ms),
        visibility_timeout: Duration::from_secs(visibility_secs),
        batch_size: 10,
    };
    let queue = JobQueue::new(pool);
    let worker = Worker::new(queue.clone(), builtin_registry(), config);
    let shutdown = worker.shutdown_handle();
    let notify = worker.notify_handle();

    tracing::info!(worker_id = %worker_id, "adjnite-worker starting");

    // Run worker loop; stop claiming on SIGTERM/Ctrl-C, then exit cleanly.
    let handle = tokio::spawn(async move {
        worker.run().await;
    });

    tokio::select! {
        _ = tokio::signal::ctrl_c() => {
            tracing::info!("ctrl-c received; stopping worker");
        }
        _ = async {
            #[cfg(unix)]
            {
                let mut sigterm = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
                    .expect("sigterm handler");
                sigterm.recv().await;
            }
            #[cfg(not(unix))]
            {
                std::future::pending::<()>().await;
            }
        } => {
            tracing::info!("SIGTERM received; stopping worker");
        }
    }

    shutdown.store(true, Ordering::SeqCst);
    notify.notify_waiters();

    // Graceful drain: wait for in-flight loop iteration to finish.
    let drain = Duration::from_secs(30);
    match tokio::time::timeout(drain, handle).await {
        Ok(res) => {
            res?;
        }
        Err(_) => {
            tracing::warn!("worker drain timed out; exiting");
        }
    }

    // metrics snapshot on exit
    match queue.metrics().await {
        Ok(m) => tracing::info!(
            queued = m.queued,
            running = m.running,
            failed = m.failed,
            dead = m.dead,
            succeeded = m.succeeded,
            "worker exit metrics"
        ),
        Err(e) => tracing::warn!(error=%e, "failed to fetch exit metrics"),
    }

    tracing::info!("adjnite-worker stopped");
    Ok(())
}
