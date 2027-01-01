use std::time::Duration;

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use futures_util::StreamExt;
use serde_json::json;
use tower::ServiceExt;
use uuid::Uuid;

use adjnite_api::config::Config;

fn test_config() -> Config {
    Config {
        env: "test".into(),
        http_addr: "127.0.0.1:8080".into(),
        database_url: std::env::var("ADJNITE_DATABASE_URL").unwrap_or_else(|_| {
            "postgres://adjnite:replace-with-local-dev-password@127.0.0.1:5432/adjnite".into()
        }),
        redis_url: std::env::var("ADJNITE_REDIS_URL")
            .unwrap_or_else(|_| "redis://127.0.0.1:6379/0".into()),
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

async fn ensure_jobs_table(pool: &sqlx::PgPool) {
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
    .execute(pool)
    .await
    .ok();
    sqlx::query("CREATE UNIQUE INDEX IF NOT EXISTS jobs_type_idempotency_key_uidx ON jobs (job_type, idempotency_key) WHERE idempotency_key IS NOT NULL").execute(pool).await.ok();
}

#[tokio::test]
async fn jobs_enqueue_get_and_sse_stream() {
    let cfg = test_config();
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(2)
        .connect(&cfg.database_url)
        .await
        .expect("db");
    ensure_jobs_table(&pool).await;

    let app = adjnite_api::app::build_router(cfg).await.unwrap();
    let owner = Uuid::new_v4();

    // Enqueue
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/jobs")
                .header("content-type", "application/json")
                .header("x-adjnite-user-id", owner.to_string())
                .body(Body::from(
                    json!({"job_type":"echo","payload":{"hello":"world"},"max_attempts":3})
                        .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::ACCEPTED);
    let body = axum::body::to_bytes(res.into_body(), 1024 * 1024)
        .await
        .unwrap();
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let job_id = v["id"].as_str().unwrap().to_string();
    assert_eq!(v["status"], "queued");
    assert_eq!(v["type"], "echo");

    // Get (authorized)
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/v1/jobs/{job_id}"))
                .header("x-adjnite-user-id", owner.to_string())
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    // SSE stream: mark job succeeded then read first event
    sqlx::query("UPDATE jobs SET status='succeeded', updated_at=now() WHERE id=$1")
        .bind(Uuid::parse_str(&job_id).unwrap())
        .execute(&pool)
        .await
        .unwrap();

    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/v1/jobs/{job_id}/events"))
                .header("x-adjnite-user-id", owner.to_string())
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let ct = res
        .headers()
        .get("content-type")
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    assert!(ct.contains("text/event-stream"));

    let mut stream = res.into_body().into_data_stream();
    let first = tokio::time::timeout(Duration::from_secs(3), stream.next())
        .await
        .expect("sse timeout")
        .expect("sse item")
        .expect("sse bytes");
    let text = String::from_utf8_lossy(&first);
    assert!(text.contains("event: job.status"));
    assert!(text.contains("\"status\":\"succeeded\""));

    // cleanup
    let _ = sqlx::query("DELETE FROM jobs WHERE id=$1")
        .bind(Uuid::parse_str(&job_id).unwrap())
        .execute(&pool)
        .await;
}

#[tokio::test]
async fn jobs_authorization_rejects_wrong_user() {
    let cfg = test_config();
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(2)
        .connect(&cfg.database_url)
        .await
        .expect("db");
    ensure_jobs_table(&pool).await;

    let app = adjnite_api::app::build_router(cfg).await.unwrap();
    let owner = Uuid::new_v4();
    let other = Uuid::new_v4();

    // Enqueue as owner
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/jobs")
                .header("content-type", "application/json")
                .header("x-adjnite-user-id", owner.to_string())
                .body(Body::from(
                    json!({"job_type":"echo","payload":{}}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::ACCEPTED);
    let body = axum::body::to_bytes(res.into_body(), 1024 * 1024)
        .await
        .unwrap();
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let job_id = v["id"].as_str().unwrap();

    // Wrong user cannot read
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/v1/jobs/{job_id}"))
                .header("x-adjnite-user-id", other.to_string())
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::FORBIDDEN);

    // Missing auth cannot read owner job
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/v1/jobs/{job_id}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

    // Wrong user cannot read events
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/v1/jobs/{job_id}/events"))
                .header("x-adjnite-user-id", other.to_string())
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::FORBIDDEN);

    let _ = sqlx::query("DELETE FROM jobs WHERE id=$1")
        .bind(Uuid::parse_str(job_id).unwrap())
        .execute(&pool)
        .await;
}
