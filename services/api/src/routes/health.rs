use axum::{extract::State, Json};
use serde::Serialize;

use crate::app::AppState;

#[derive(Serialize)]
pub struct HealthStatus {
    pub status: &'static str,
    pub env: String,
}

pub async fn health(State(state): State<AppState>) -> Json<HealthStatus> {
    Json(HealthStatus {
        status: "ok",
        env: state.config.env.clone(),
    })
}

pub async fn ready(State(_state): State<AppState>) -> Json<HealthStatus> {
    // Phase 1: check DB/Redis/storage/migrations/Groq config presence.
    Json(HealthStatus {
        status: "ready",
        env: _state.config.env.clone(),
    })
}
