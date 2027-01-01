use axum::Router;
use sqlx::postgres::PgPoolOptions;
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};

use adjnite_jobs::JobQueue;

use crate::{config::Config, routes};

#[derive(Clone)]
pub struct AppState {
    pub config: Config,
    pub groq: adjnite_ai_gateway::GroqGateway,
    pub db: Option<sqlx::PgPool>,
    pub redis: Option<redis::Client>,
    pub jobs: Option<JobQueue>,
}

pub async fn build_router(config: Config) -> anyhow::Result<Router> {
    config.validate_startup()?;
    let groq = adjnite_ai_gateway::GroqGateway::new(config.groq_config())
        .map_err(|e| anyhow::anyhow!(e.to_string()))?;

    let db = match PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(std::time::Duration::from_secs(3))
        .connect(&config.database_url)
        .await
    {
        Ok(pool) => {
            // Best-effort migrations (ignore if already applied / no permission issues in dev).
            if let Err(e) = sqlx::query("SELECT 1").execute(&pool).await {
                tracing::warn!(error = %e, "db ping failed after connect");
            }
            Some(pool)
        }
        Err(e) => {
            tracing::warn!(error = %e, "database not connected (continuing in degraded mode)");
            None
        }
    };

    let redis = match redis::Client::open(config.redis_url.clone()) {
        Ok(client) => match client.get_multiplexed_async_connection().await {
            Ok(mut conn) => {
                let pong: Result<String, _> = redis::cmd("PING").query_async(&mut conn).await;
                if let Err(e) = pong {
                    tracing::warn!(error = %e, "redis ping failed (continuing)");
                }
                Some(client)
            }
            Err(e) => {
                tracing::warn!(error = %e, "redis not connected (continuing in degraded mode)");
                None
            }
        },
        Err(e) => {
            tracing::warn!(error = %e, "invalid redis url (continuing in degraded mode)");
            None
        }
    };

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let jobs = db.as_ref().map(|p| JobQueue::new(p.clone()));
    let state = AppState {
        config,
        groq,
        db,
        redis,
        jobs,
    };
    Ok(routes::router(state)
        .layer(TraceLayer::new_for_http())
        .layer(cors))
}
