//! `${NAME}` and `${NAME:-default}` expansion, as in python-dotenv.

use std::collections::HashMap;

use super::Entry;

/// Expands `${NAME}` and `${NAME:-default}` in every value, in file order.
/// Names defined earlier in the file take precedence over `lookup`.
pub(super) fn expand(entries: Vec<Entry>, lookup: impl Fn(&str) -> Option<String>) -> Vec<Entry> {
    let mut defined: HashMap<String, Option<String>> = HashMap::new();
    let mut expanded = Vec::with_capacity(entries.len());

    for (key, value) in entries {
        let value = value.map(|value| {
            substitute(&value, |name| match defined.get(name) {
                Some(earlier) => Some(earlier.clone().unwrap_or_default()),
                None => lookup(name),
            })
        });
        defined.insert(key.clone(), value.clone());
        expanded.push((key, value));
    }
    expanded
}

/// Replaces each `${NAME}` / `${NAME:-default}` occurrence in `value`.
fn substitute(value: &str, resolve: impl Fn(&str) -> Option<String>) -> String {
    let chars: Vec<char> = value.chars().collect();
    let mut result = String::with_capacity(value.len());
    let mut index = 0;

    while index < chars.len() {
        if let Some((name, default, end)) = variable_at(&chars, index) {
            let replacement = resolve(&name).unwrap_or_else(|| default.unwrap_or_default());
            result.push_str(&replacement);
            index = end;
        } else {
            result.push(chars[index]);
            index += 1;
        }
    }
    result
}

/// Matches `${name}` or `${name:-default}` at `start`, where `name` contains
/// neither `}` nor `:` and `default` contains no `}`.
/// Returns the name, the default, and the index after the closing brace.
fn variable_at(chars: &[char], start: usize) -> Option<(String, Option<String>, usize)> {
    if chars.get(start) != Some(&'$') || chars.get(start + 1) != Some(&'{') {
        return None;
    }
    let mut index = start + 2;
    let mut name = String::new();
    while let Some(&character) = chars.get(index) {
        if character == '}' || character == ':' {
            break;
        }
        name.push(character);
        index += 1;
    }
    match chars.get(index) {
        Some('}') => Some((name, None, index + 1)),
        Some(':') if chars.get(index + 1) == Some(&'-') => {
            index += 2;
            let mut default = String::new();
            while let Some(&character) = chars.get(index) {
                if character == '}' {
                    return Some((name, Some(default), index + 1));
                }
                default.push(character);
                index += 1;
            }
            None
        }
        _ => None,
    }
}
