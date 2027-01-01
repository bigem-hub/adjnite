use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod jobs;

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

    tracing::info!("adjnite-worker starting (Phase 0 skeleton)");
    // Phase 2+: poll Redis/DB job queue; run ingestion/embeddings/reviews/briefings/exports/deletions.
    loop {
        tokio::time::sleep(std::time::Duration::from_secs(30)).await;
        tracing::debug!("worker idle tick");
    }
}
