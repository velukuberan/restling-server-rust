//! `.env` file reader compatible with python-dotenv 1.2.4, the version used
//! by the reference implementation (through pydantic-settings).
//!
//! The grammar follows python-dotenv's parser: optional `export` prefix,
//! single-quoted or unquoted keys, single-quoted, double-quoted (both may span
//! lines) or unquoted values, and `#` comments. Statements that cannot be
//! parsed are skipped. Values are then expanded: `${NAME}` and
//! `${NAME:-default}` are replaced, while a bare `$NAME` stays literal.
//!
//! The file is only read. Nothing is written into the process environment.

mod expand;
mod parser;
#[cfg(test)]
mod tests;

use std::path::Path;

use super::ConfigError;
use expand::expand;
use parser::parse;

/// One `.env` entry. The value is `None` for a key without `=`.
pub(super) type Entry = (String, Option<String>);

/// Reads and expands the `.env` file at `path`.
///
/// A missing path, or a path that is not a regular file, yields no entries.
/// `lookup` resolves names that are not defined earlier in the file.
pub(super) fn read(
    path: &Path,
    lookup: impl Fn(&str) -> Option<String>,
) -> Result<Vec<Entry>, ConfigError> {
    let is_file = std::fs::metadata(path).is_ok_and(|metadata| metadata.is_file());
    if !is_file {
        return Ok(Vec::new());
    }
    let content = std::fs::read_to_string(path).map_err(|_| ConfigError)?;
    Ok(expand(parse(&content), lookup))
}
