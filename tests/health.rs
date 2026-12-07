//! Health endpoint contract (reference: `tests/integration/api/test_health.py`).

// Test code: a panic is how a test reports failure.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use restling_server::app::{AppState, router};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tower::ServiceExt;

#[tokio::test]
async fn health_returns_service_status() {
    // Liveness never touches the database: this pool is never connected.
    let pool = PgPoolOptions::new().connect_lazy_with(PgConnectOptions::new());
    let app = router(AppState::new(pool, 1));

    let response = app
        .oneshot(Request::get("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(
        json,
        serde_json::json!({"status": "ok", "service": "restling-server"})
    );
}
