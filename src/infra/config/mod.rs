//! Server configuration (reference: `core/config.py`).
//!
//! Settings are read from the process environment and from a `.env` file in
//! the current directory. Environment variables take precedence over `.env`.
//! Variable names are matched case-insensitively, as in the reference.
//!
//! The `.env` file is only read. It is never written into the process
//! environment.
//!
//! Only the database settings are ported so far. The remaining reference
//! settings are added with the features that use them.

mod dotenv;
mod sources;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::path::Path;

use crate::infra::secret::Secret;
use dotenv::Entry;
use sources::Values;

const DOTENV_FILE: &str = ".env";

const POSTGRES_USER: &str = "postgres_user";
const POSTGRES_PASSWORD: &str = "postgres_password";
const POSTGRES_DB: &str = "postgres_db";
const POSTGRES_HOST: &str = "postgres_host";
const POSTGRES_PORT: &str = "postgres_port";
const CONNECT_TIMEOUT: &str = "restling_database_connect_timeout_seconds";
const POOL_TIMEOUT: &str = "restling_database_pool_timeout_seconds";
const READINESS_TIMEOUT: &str = "restling_database_readiness_timeout_seconds";

const DEFAULT_POSTGRES_HOST: &str = "127.0.0.1";
const DEFAULT_POSTGRES_PORT: u16 = 5432;
const DEFAULT_CONNECT_TIMEOUT_SECONDS: u64 = 3;
const DEFAULT_POOL_TIMEOUT_SECONDS: u64 = 3;
const DEFAULT_READINESS_TIMEOUT_SECONDS: u32 = 2;

/// Invalid or incomplete configuration.
///
/// Deliberately carries no detail: validation details may contain raw input
/// values, including secrets.
#[derive(Debug, thiserror::Error)]
#[error("Invalid or incomplete server configuration. Check environment variables and .env.")]
pub struct ConfigError;

/// Validated PostgreSQL connection settings.
#[derive(Debug, Clone)]
pub struct DatabaseSettings {
    user: String,
    password: Secret,
    database: String,
    host: String,
    port: u16,
    connect_timeout_seconds: u64,
    pool_timeout_seconds: u64,
    readiness_timeout_seconds: u32,
}

impl DatabaseSettings {
    /// Loads the settings from the process environment and `.env`.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError`] when a required setting is missing, a value is
    /// invalid, or `.env` exists but cannot be read.
    pub fn load() -> Result<Self, ConfigError> {
        let environment: HashMap<String, String> = std::env::vars_os()
            .filter_map(|(name, value)| {
                let name = name.into_string().ok()?;
                Some((name, value.to_string_lossy().into_owned()))
            })
            .collect();
        let dotenv = dotenv::read(Path::new(DOTENV_FILE), |name| {
            environment.get(name).cloned()
        })?;
        Self::from_sources(environment, dotenv)
    }

    /// Builds the settings from environment and `.env` entries.
    /// Environment entries take precedence.
    fn from_sources(
        environment: impl IntoIterator<Item = (String, String)>,
        dotenv: impl IntoIterator<Item = Entry>,
    ) -> Result<Self, ConfigError> {
        let values = Values::merge(environment, dotenv);

        Ok(Self {
            user: values.required_non_empty(POSTGRES_USER)?,
            password: Secret::new(values.required(POSTGRES_PASSWORD)?),
            database: values.required_non_empty(POSTGRES_DB)?,
            host: values
                .optional(POSTGRES_HOST)
                .unwrap_or(DEFAULT_POSTGRES_HOST)
                .to_owned(),
            port: values.integer(POSTGRES_PORT, DEFAULT_POSTGRES_PORT, 1, u16::MAX)?,
            connect_timeout_seconds: values.integer(
                CONNECT_TIMEOUT,
                DEFAULT_CONNECT_TIMEOUT_SECONDS,
                2,
                u64::MAX,
            )?,
            pool_timeout_seconds: values.integer(
                POOL_TIMEOUT,
                DEFAULT_POOL_TIMEOUT_SECONDS,
                1,
                u64::MAX,
            )?,
            readiness_timeout_seconds: values.integer(
                READINESS_TIMEOUT,
                DEFAULT_READINESS_TIMEOUT_SECONDS,
                1,
                2_147_483,
            )?,
        })
    }

    /// PostgreSQL role name.
    pub fn user(&self) -> &str {
        &self.user
    }

    /// PostgreSQL role password.
    pub fn password(&self) -> &Secret {
        &self.password
    }

    /// PostgreSQL database name.
    pub fn database(&self) -> &str {
        &self.database
    }

    /// PostgreSQL host.
    pub fn host(&self) -> &str {
        &self.host
    }

    /// PostgreSQL port.
    pub fn port(&self) -> u16 {
        self.port
    }

    /// Time limit for opening a new database connection, in seconds.
    pub fn connect_timeout_seconds(&self) -> u64 {
        self.connect_timeout_seconds
    }

    /// Time limit for acquiring a pooled connection, in seconds.
    pub fn pool_timeout_seconds(&self) -> u64 {
        self.pool_timeout_seconds
    }

    /// Statement timeout of the readiness probe, in seconds.
    pub fn readiness_timeout_seconds(&self) -> u32 {
        self.readiness_timeout_seconds
    }
}
