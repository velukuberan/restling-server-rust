//! Database readiness contracts and PostgreSQL failure recovery
//! (reference: `tests/integration/api/test_readiness.py`).
//!
//! Each test receives its own empty database from `#[sqlx::test]`.
//!
//! Not ported: the reference test that delays the probe's `SELECT 1` until
//! PostgreSQL cancels it with the statement timeout. It intercepts the
//! probe query through an SQLAlchemy event hook, which this port does not
//! add to production code. Statement-timeout locality is still verified.

// Test code: a panic is how a test reports failure.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use restling_server::app::{AppState, router};
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use sqlx::{AssertSqlSafe, Connection, PgConnection};
use tower::ServiceExt;

/// Pool and readiness timeouts used by the reference tests (1 second).
const TEST_TIMEOUT_SECONDS: u32 = 1;

fn pool(connect: PgConnectOptions, max_connections: u32) -> PgPool {
    PgPoolOptions::new()
        .max_connections(max_connections)
        .acquire_timeout(Duration::from_secs(TEST_TIMEOUT_SECONDS.into()))
        .connect_lazy_with(connect)
}

fn app(pool: PgPool) -> Router {
    router(AppState::new(pool, TEST_TIMEOUT_SECONDS))
}

/// A name that is unique across concurrently running tests.
fn unique_name(prefix: &str) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("{prefix}_{}_{nanos}", std::process::id())
}

async fn get(app: &Router, path: &str) -> (StatusCode, Option<String>, Value) {
    let response = app
        .clone()
        .oneshot(Request::get(path).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let cache_control = response
        .headers()
        .get(header::CACHE_CONTROL)
        .map(|value| value.to_str().unwrap().to_owned());
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (
        status,
        cache_control,
        serde_json::from_slice(&body).unwrap(),
    )
}

async fn assert_ready(app: &Router) {
    let (status, cache_control, body) = get(app, "/ready").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body,
        json!({"status": "ready", "service": "restling-server"})
    );
    assert_eq!(cache_control.as_deref(), Some("no-store"));
}

async fn assert_unavailable(app: &Router) {
    let (status, cache_control, body) = get(app, "/ready").await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        body,
        json!({"error": {"code": "DATABASE_UNAVAILABLE", "message": "Database is unavailable."}})
    );
    assert_eq!(cache_control.as_deref(), Some("no-store"));

    let (status, _, body) = get(app, "/health").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!({"status": "ok", "service": "restling-server"}));
}

fn connections_in_use(pool: &PgPool) -> usize {
    pool.size() as usize - pool.num_idle()
}

/// Waits until every connection is back in the pool. sqlx returns a
/// connection in a background task after use, so this allows a short delay.
async fn assert_all_released(pool: &PgPool) {
    for _ in 0..100 {
        if connections_in_use(pool) == 0 {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("{} connection(s) not released", connections_in_use(pool));
}

#[sqlx::test]
async fn readiness_uses_real_database_and_releases_connection(
    _: PgPoolOptions,
    connect: PgConnectOptions,
) {
    let pool = pool(connect, 5);
    let app = app(pool.clone());

    assert_all_released(&pool).await;
    assert_ready(&app).await;
    assert_all_released(&pool).await;
    assert_ready(&app).await;
    assert_all_released(&pool).await;
}

#[sqlx::test]
async fn readiness_reports_missing_database_without_affecting_liveness(
    _: PgPoolOptions,
    connect: PgConnectOptions,
) {
    let missing = connect.database(&unique_name("restling_missing"));

    assert_unavailable(&app(pool(missing, 5))).await;
}

#[sqlx::test]
async fn readiness_recovers_from_connection_failure(_: PgPoolOptions, connect: PgConnectOptions) {
    // A real login failure: a temporary role is refused, then allowed again.
    let role = unique_name("restling_probe");
    let mut admin = PgConnection::connect_with(&connect).await.unwrap();
    sqlx::query(AssertSqlSafe(format!(
        "CREATE ROLE \"{role}\" LOGIN PASSWORD 'synthetic-probe-password'"
    )))
    .execute(&mut admin)
    .await
    .unwrap();

    let probe_pool = pool(
        connect
            .clone()
            .username(&role)
            .password("synthetic-probe-password"),
        5,
    );
    let app = app(probe_pool.clone());
    assert_ready(&app).await;

    // Refuse new logins and drop the pooled connection, forcing a reconnect.
    sqlx::query(AssertSqlSafe(format!("ALTER ROLE \"{role}\" NOLOGIN")))
        .execute(&mut admin)
        .await
        .unwrap();
    sqlx::query("SELECT pg_terminate_backend(pid) FROM pg_stat_activity WHERE usename = $1")
        .bind(&role)
        .execute(&mut admin)
        .await
        .unwrap();
    assert_unavailable(&app).await;

    sqlx::query(AssertSqlSafe(format!("ALTER ROLE \"{role}\" LOGIN")))
        .execute(&mut admin)
        .await
        .unwrap();
    assert_ready(&app).await;

    probe_pool.close().await;
    sqlx::query(AssertSqlSafe(format!("DROP ROLE \"{role}\"")))
        .execute(&mut admin)
        .await
        .unwrap();
}

#[sqlx::test]
async fn readiness_reports_pool_exhaustion_and_recovers(
    _: PgPoolOptions,
    connect: PgConnectOptions,
) {
    let pool = pool(connect, 1);
    let app = app(pool.clone());
    assert_ready(&app).await;

    let held = pool.acquire().await.unwrap();
    assert_unavailable(&app).await;
    drop(held);

    assert_ready(&app).await;
}

#[sqlx::test]
async fn readiness_statement_timeout_is_local(_: PgPoolOptions, connect: PgConnectOptions) {
    // One connection, so the probe and the checks use the same session.
    let pool = pool(connect, 1);
    let app = app(pool.clone());
    let show = "SHOW statement_timeout";
    let original: String = sqlx::query_scalar(show).fetch_one(&pool).await.unwrap();

    assert_ready(&app).await;

    let after: String = sqlx::query_scalar(show).fetch_one(&pool).await.unwrap();
    assert_eq!(after, original);
    assert_ne!(after, format!("{TEST_TIMEOUT_SECONDS}s"));
    assert_all_released(&pool).await;
    assert_ready(&app).await;
}
