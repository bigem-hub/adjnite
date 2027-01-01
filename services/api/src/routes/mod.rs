use axum::{
    routing::{delete, get, patch, post},
    Router,
};

use crate::app::AppState;

pub mod demo;
pub mod health;
pub mod jobs;
pub mod stubs;

pub fn router(state: AppState) -> Router {
    let v1 = Router::new()
        .route("/health", get(health::health))
        .route("/ready", get(health::ready))
        // auth
        .route("/auth/register", post(stubs::not_implemented))
        .route("/auth/login", post(stubs::not_implemented))
        .route("/auth/refresh", post(stubs::not_implemented))
        .route("/auth/logout", post(stubs::not_implemented))
        .route("/auth/logout-all", post(stubs::not_implemented))
        .route("/auth/devices", get(stubs::not_implemented))
        .route("/auth/devices/:device_id", delete(stubs::not_implemented))
        .route("/auth/google/start", post(stubs::not_implemented))
        .route("/auth/google/callback", post(stubs::not_implemented))
        .route(
            "/auth/passkeys/register/options",
            post(stubs::not_implemented),
        )
        .route(
            "/auth/passkeys/register/verify",
            post(stubs::not_implemented),
        )
        .route("/auth/passkeys/login/options", post(stubs::not_implemented))
        .route("/auth/passkeys/login/verify", post(stubs::not_implemented))
        // profile/goals/planning
        .route(
            "/me",
            get(stubs::not_implemented).patch(stubs::not_implemented),
        )
        .route(
            "/life-areas",
            get(stubs::not_implemented).post(stubs::not_implemented),
        )
        .route(
            "/goals",
            get(stubs::not_implemented).post(stubs::not_implemented),
        )
        .route(
            "/goals/:goal_id",
            get(stubs::not_implemented)
                .patch(stubs::not_implemented)
                .delete(stubs::not_implemented),
        )
        .route("/goals/generate", post(stubs::not_implemented))
        .route("/plans/today", get(stubs::not_implemented))
        .route("/plans/replan", post(stubs::not_implemented))
        // journal/checkins
        .route(
            "/journal",
            get(stubs::not_implemented).post(stubs::not_implemented),
        )
        .route(
            "/journal/:entry_id",
            patch(stubs::not_implemented).delete(stubs::not_implemented),
        )
        .route("/checkins", post(stubs::not_implemented))
        .route("/checkins/voice", post(stubs::not_implemented))
        // ingestion/ask/briefings
        .route("/ingestions/uploads", post(stubs::not_implemented))
        .route("/sources", get(stubs::not_implemented))
        .route("/sources/:source_id", get(stubs::not_implemented))
        .route("/ask", post(stubs::not_implemented))
        // demo (local, no DB) - uses Groq when configured
        .route("/demo/plan", post(demo::plan))
        .route("/demo/ask", post(demo::ask))
        .route("/meta", get(demo::meta))
        .route("/briefings/weekly", post(stubs::not_implemented))
        .route("/recaps/monthly", post(stubs::not_implemented))
        // jobs
        .route("/jobs", get(jobs::list_dead_jobs).post(jobs::enqueue_job))
        .route("/jobs/:job_id", get(jobs::get_job))
        .route("/jobs/:job_id/events", get(jobs::job_events))
        .route("/jobs/:job_id/requeue", post(jobs::requeue_dead_job))
        // sync/usage/privacy
        .route("/sync/pull", get(stubs::not_implemented))
        .route("/sync/push", post(stubs::not_implemented))
        .route("/usage", get(stubs::not_implemented))
        .route("/privacy/export", post(stubs::not_implemented))
        .route("/privacy/delete", post(stubs::not_implemented));

    Router::new()
        .route("/health", get(health::health))
        .route("/ready", get(health::ready))
        .nest("/v1", v1)
        .with_state(state)
}
