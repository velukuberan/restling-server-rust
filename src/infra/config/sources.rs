//! Merging configuration sources and parsing raw values.

use std::collections::HashMap;

use super::ConfigError;
use super::dotenv::Entry;

/// Configuration values keyed by lowercase name.
///
/// A `None` value comes from a `.env` key without `=` and counts as absent.
pub(super) struct Values(HashMap<String, Option<String>>);

impl Values {
    /// Merges `.env` and environment entries. Names are matched
    /// case-insensitively, and environment entries take precedence.
    pub(super) fn merge(
        environment: impl IntoIterator<Item = (String, String)>,
        dotenv: impl IntoIterator<Item = Entry>,
    ) -> Self {
        let mut values = HashMap::new();
        for (name, value) in dotenv {
            values.insert(name.to_lowercase(), value);
        }
        for (name, value) in environment {
            values.insert(name.to_lowercase(), Some(value));
        }
        Self(values)
    }

    pub(super) fn optional(&self, name: &str) -> Option<&str> {
        self.0.get(name).and_then(|value| value.as_deref())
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
        let value = parse_integer(raw).ok_or(ConfigError)?;
        if value < minimum.into() || value > maximum.into() {
            return Err(ConfigError);
        }
        T::try_from(value).map_err(|_| ConfigError)
    }
}

/// Parses an integer the way pydantic does for string input: surrounding
/// whitespace is ignored, an optional sign, ASCII digits with single
/// underscores between digits, and an optional fraction of zeros only
/// (for example `" 5_433.0 "`).
pub(super) fn parse_integer(raw: &str) -> Option<i128> {
    let text = raw.trim();
    let (negative, unsigned) = match text.as_bytes().first() {
        Some(b'+') => (false, &text[1..]),
        Some(b'-') => (true, &text[1..]),
        _ => (false, text),
    };
    let (whole, fraction) = match unsigned.split_once('.') {
        Some((whole, fraction)) => (whole, Some(fraction)),
        None => (unsigned, None),
    };
    if let Some(fraction) = fraction
        && (fraction.is_empty() || !fraction.bytes().all(|byte| byte == b'0'))
    {
        return None;
    }
    if !is_digit_groups(whole) {
        return None;
    }
    let magnitude: i128 = whole.replace('_', "").parse().ok()?;
    Some(if negative { -magnitude } else { magnitude })
}

/// ASCII digits, optionally separated by single underscores.
fn is_digit_groups(text: &str) -> bool {
    !text.is_empty()
        && text
            .split('_')
            .all(|group| !group.is_empty() && group.bytes().all(|byte| byte.is_ascii_digit()))
}
