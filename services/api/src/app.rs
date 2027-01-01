use axum::Router;
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};

use crate::{config::Config, routes};

#[derive(Clone)]
pub struct AppState {
    pub config: Config,
    pub groq: adjnite_ai_gateway::GroqGateway,
}

pub async fn build_router(config: Config) -> anyhow::Result<Router> {
    // Phase 1 will initialize DB/Redis/S3 here.
    config.validate_startup()?;
    let groq = adjnite_ai_gateway::GroqGateway::new(config.groq_config())
        .map_err(|e| anyhow::anyhow!(e.to_string()))?;

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let state = AppState { config, groq };
    Ok(routes::router(state)
        .layer(TraceLayer::new_for_http())
        .layer(cors))
}
