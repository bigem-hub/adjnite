use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use tower::ServiceExt;

use adjnite_api::config::Config;

fn test_config() -> Config {
    Config {
        env: "test".into(),
        http_addr: "127.0.0.1:8080".into(),
        database_url: std::env::var("ADJNITE_DATABASE_URL").unwrap_or_else(|_| "postgres://adjnite:replace-with-local-dev-password@127.0.0.1:5432/adjnite".into()),
        redis_url: std::env::var("ADJNITE_REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:6379/0".into()),
        groq_api_key: "test-key".into(),
        groq_base_url: "https://api.groq.com/openai/v1".into(),
        groq_chat_model: "openai/gpt-oss-120b".into(),
        groq_chat_fallback_model: "openai/gpt-oss-20b".into(),
        groq_stt_model: "whisper-large-v3-turbo".into(),
        groq_tts_model: "canopylabs/orpheus-v1-english".into(),
        groq_timeout_ms: 30_000,
        groq_max_retries: 2,
    }
}

#[tokio::test]
async fn health_ok() {
    let app = adjnite_api::app::build_router(test_config()).await.unwrap();
    let res = app
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn v1_stub_returns_problem_json() {
    let app = adjnite_api::app::build_router(test_config()).await.unwrap();
    let res = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/auth/login")
                .header("content-type", "application/json")
                .body(Body::from("{}"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NOT_IMPLEMENTED);
    let ct = res.headers().get("content-type").unwrap().to_str().unwrap();
    assert!(ct.contains("application/problem+json"));
}
