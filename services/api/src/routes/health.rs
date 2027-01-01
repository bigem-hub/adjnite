use axum::{extract::State, http::StatusCode, Json};
use serde::Serialize;

use crate::app::AppState;

#[derive(Serialize)]
pub struct HealthStatus {
    pub status: &'static str,
    pub env: String,
}

#[derive(Serialize)]
pub struct ReadyStatus {
    pub status: &'static str,
    pub env: String,
    pub db: bool,
    pub redis: bool,
    pub groq_configured: bool,
}

pub async fn health(State(state): State<AppState>) -> Json<HealthStatus> {
    Json(HealthStatus {
        status: "ok",
        env: state.config.env.clone(),
    })
}

pub async fn ready(State(state): State<AppState>) -> (StatusCode, Json<ReadyStatus>) {
    let db = if let Some(pool) = &state.db {
        sqlx::query_scalar::<_, i32>("SELECT 1").fetch_one(pool).await.is_ok()
    } else { false };
    let redis = if let Some(client) = &state.redis {
        match client.get_multiplexed_async_connection().await {
            Ok(mut conn) => redis::cmd("PING").query_async::<String>(&mut conn).await.is_ok(),
            Err(_) => false,
        }
    } else { false };
    let groq_configured = !state.config.groq_api_key.trim().is_empty()
        && state.config.groq_api_key != "replace-with-groq-api-key";
    let ok = db && redis;
    (
        if ok { StatusCode::OK } else { StatusCode::SERVICE_UNAVAILABLE },
        Json(ReadyStatus {
            status: if ok { "ready" } else { "degraded" },
            env: state.config.env.clone(),
            db,
            redis,
            groq_configured,
        }),
    )
}
