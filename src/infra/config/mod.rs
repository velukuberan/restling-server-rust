//! Server configuration (reference: `core/config.py`).
//!
//! Settings are read from the process environment and from a `.env` file in
//! the current directory. Environment variables take precedence over `.env`.
//! Variable names are matched case-insensitively, as in the reference.
//!
//! The `.env` file is only read. It is never written into the process
//! environment.
//!
//! Only the database settings of the reference are ported so far; the
//! remaining reference settings are added with the features that use them.
//! The server settings are specific to this port: the reference relies on
//! uvicorn for its listen address.

mod database;
mod dotenv;
mod server;
mod sources;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::path::Path;

pub use database::DatabaseSettings;
use dotenv::Entry;
pub use server::ServerSettings;
use sources::Values;

const DOTENV_FILE: &str = ".env";

/// Invalid or incomplete configuration.
///
/// Deliberately carries no detail: validation details may contain raw input
/// values, including secrets.
#[derive(Debug, thiserror::Error)]
#[error("Invalid or incomplete server configuration. Check environment variables and .env.")]
pub struct ConfigError;

/// Validated server configuration.
#[derive(Debug, Clone)]
pub struct Settings {
    database: DatabaseSettings,
    server: ServerSettings,
}

impl Settings {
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
            database: DatabaseSettings::from_values(&values)?,
            server: ServerSettings::from_values(&values)?,
        })
    }

    /// PostgreSQL connection settings.
    pub fn database(&self) -> &DatabaseSettings {
        &self.database
    }

    /// HTTP server settings.
    pub fn server(&self) -> &ServerSettings {
        &self.server
    }
}
