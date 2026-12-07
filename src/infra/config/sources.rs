//! Reading and merging configuration sources, and parsing raw values.

use std::collections::HashMap;
use std::path::Path;

use super::ConfigError;

/// Configuration values keyed by lowercase name.
pub(super) struct Values(HashMap<String, String>);

impl Values {
    /// Merges `.env` and environment entries. Names are matched
    /// case-insensitively, and environment entries take precedence.
    pub(super) fn merge(
        environment: impl IntoIterator<Item = (String, String)>,
        dotenv: impl IntoIterator<Item = (String, String)>,
    ) -> Self {
        let mut values = HashMap::new();
        for (name, value) in dotenv.into_iter().chain(environment) {
            values.insert(name.to_lowercase(), value);
        }
        Self(values)
    }

    pub(super) fn optional(&self, name: &str) -> Option<&str> {
        self.0.get(name).map(String::as_str)
    }

    pub(super) fn required(&self, name: &str) -> Result<String, ConfigError> {
        self.optional(name).map(str::to_owned).ok_or(ConfigError)
    }

    pub(super) fn required_non_empty(&self, name: &str) -> Result<String, ConfigError> {
        let value = self.required(name)?;
        if value.is_empty() {
            return Err(ConfigError);
        }
        Ok(value)
    }

    /// Parses an integer within `minimum..=maximum`, or returns `default`
    /// when the setting is absent. An empty value is invalid, not absent.
    pub(super) fn integer<T>(
        &self,
        name: &str,
        default: T,
        minimum: T,
        maximum: T,
    ) -> Result<T, ConfigError>
    where
        T: TryFrom<i128> + Into<i128> + Copy,
    {
        let Some(raw) = self.optional(name) else {
            return Ok(default);
        };
        let value: i128 = raw.parse().map_err(|_| ConfigError)?;
        if value < minimum.into() || value > maximum.into() {
            return Err(ConfigError);
        }
        T::try_from(value).map_err(|_| ConfigError)
    }
}

/// Reads `.env` entries without modifying the process environment.
/// A missing file yields no entries.
pub(super) fn read_dotenv(path: &Path) -> Result<Vec<(String, String)>, ConfigError> {
    match dotenvy::from_path_iter(path) {
        Ok(entries) => entries
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| ConfigError),
        Err(error) if error.not_found() => Ok(Vec::new()),
        Err(_) => Err(ConfigError),
    }
}
