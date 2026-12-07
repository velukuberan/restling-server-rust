//! PostgreSQL connection pool and readiness probe
//! (reference: `core/database.py`).

use std::time::Duration;

use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};

use crate::infra::config::DatabaseSettings;

/// Maximum pool size. Matches the reference engine's default capacity
/// (SQLAlchemy `QueuePool`: 5 pooled plus 10 overflow connections).
const MAX_CONNECTIONS: u32 = 15;

/// Creates the application connection pool without connecting.
///
/// Connections are opened on first use, so the server starts even when
/// PostgreSQL is unavailable. Pooled connections are checked before use,
/// like the reference's `pool_pre_ping`.
///
/// sqlx bounds waiting for a pooled connection and opening a new one with a
/// single deadline: the pool timeout. The connect timeout setting therefore
/// has no separate effect.
pub fn connect_lazy(settings: &DatabaseSettings) -> PgPool {
    pool_options(settings.pool_timeout_seconds()).connect_lazy_with(connect_options(settings))
}

fn connect_options(settings: &DatabaseSettings) -> PgConnectOptions {
    PgConnectOptions::new()
        .host(settings.host())
        .port(settings.port())
        .username(settings.user())
        .password(settings.password().expose())
        .database(settings.database())
}

fn pool_options(pool_timeout_seconds: u64) -> PgPoolOptions {
    PgPoolOptions::new()
        .max_connections(MAX_CONNECTIONS)
        .acquire_timeout(Duration::from_secs(pool_timeout_seconds))
        .test_before_acquire(true)
}

/// Reports whether PostgreSQL accepts a connection and executes a query.
///
/// The probe runs in its own transaction with a transaction-local statement
/// timeout, then rolls back, so the setting never leaks into the next use of
/// the pooled connection. Failures are reported only as "not ready": the
/// probe is an availability signal, not a diagnostic.
pub(crate) async fn is_ready(pool: &PgPool, timeout_seconds: u32) -> bool {
    matches!(probe(pool, timeout_seconds).await, Ok(true))
}

async fn probe(pool: &PgPool, timeout_seconds: u32) -> Result<bool, sqlx::Error> {
    let mut transaction = pool.begin().await?;
    sqlx::query("SELECT set_config('statement_timeout', $1, true)")
        .bind(format!("{timeout_seconds}s"))
        .execute(&mut *transaction)
        .await?;
    let one: i32 = sqlx::query_scalar("SELECT 1")
        .fetch_one(&mut *transaction)
        .await?;
    transaction.rollback().await?;
    Ok(one == 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pool_timeout_reaches_pool() {
        let options = pool_options(4);

        assert_eq!(options.get_acquire_timeout(), Duration::from_secs(4));
        assert_eq!(options.get_max_connections(), MAX_CONNECTIONS);
        assert!(options.get_test_before_acquire());
    }
}
