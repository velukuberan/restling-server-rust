//! Application router and application-level endpoints
//! (reference: `main.py`).

use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;
use sqlx::PgPool;

use crate::infra::database;

const SERVICE: &str = "restling-server";

/// Shared state of all request handlers.
#[derive(Clone)]
pub struct AppState {
    pool: PgPool,
    readiness_timeout_seconds: u32,
}

impl AppState {
    /// Creates the state from the database pool and the readiness probe's
    /// statement timeout in seconds.
    pub fn new(pool: PgPool, readiness_timeout_seconds: u32) -> Self {
        Self {
            pool,
            readiness_timeout_seconds,
        }
    }
}

/// Builds the application router.
pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/ready", get(readiness))
        .with_state(state)
}

#[derive(Serialize)]
struct ServiceStatus {
    status: &'static str,
    service: &'static str,
}

/// Standard error response body: `{"error": {"code": ..., "message": ...}}`.
#[derive(Serialize)]
struct ErrorBody {
    error: ErrorDetail,
}

#[derive(Serialize)]
struct ErrorDetail {
    code: &'static str,
    message: &'static str,
}

/// Process liveness. Never touches the database.
async fn health() -> Json<ServiceStatus> {
    Json(ServiceStatus {
        status: "ok",
        service: SERVICE,
    })
}

/// Database readiness, independent of process liveness. Never cached.
async fn readiness(State(state): State<AppState>) -> Response {
    let no_store = [(header::CACHE_CONTROL, "no-store")];

    if database::is_ready(&state.pool, state.readiness_timeout_seconds).await {
        let body = ServiceStatus {
            status: "ready",
            service: SERVICE,
        };
        return (StatusCode::OK, no_store, Json(body)).into_response();
    }

    let body = ErrorBody {
        error: ErrorDetail {
            code: "DATABASE_UNAVAILABLE",
            message: "Database is unavailable.",
        },
    };
    (StatusCode::SERVICE_UNAVAILABLE, no_store, Json(body)).into_response()
}
