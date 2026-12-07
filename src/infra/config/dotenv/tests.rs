//! Tests for the `.env` reader. Expected values were produced by
//! python-dotenv 1.2.4, the version locked by the reference implementation,
//! with `FOO=envfoo` as the only environment variable.

use super::*;

fn environment(name: &str) -> Option<String> {
    (name == "FOO").then(|| "envfoo".to_owned())
}

fn entries(expected: &[(&str, Option<&str>)]) -> Vec<Entry> {
    expected
        .iter()
        .map(|(key, value)| ((*key).to_owned(), value.map(str::to_owned)))
        .collect()
}

fn assert_parses(content: &str, expected: &[(&str, Option<&str>)]) {
    assert_eq!(
        expand(parse(content), environment),
        entries(expected),
        "{content:?}"
    );
}

#[test]
fn dollar_unquoted() {
    assert_parses("A=pa$word", &[("A", Some("pa$word"))]);
}

#[test]
fn dollar_double_quoted() {
    assert_parses("A=\"pa$word\"", &[("A", Some("pa$word"))]);
}

#[test]
fn dollar_single_quoted() {
    assert_parses("A='pa$word'", &[("A", Some("pa$word"))]);
}

#[test]
fn braces_from_environment() {
    assert_parses("A=x${FOO}y", &[("A", Some("xenvfooy"))]);
}

#[test]
fn braces_default() {
    assert_parses("A=${MISSING:-fallback}", &[("A", Some("fallback"))]);
}

#[test]
fn braces_missing() {
    assert_parses("A=<${MISSING}>", &[("A", Some("<>"))]);
}

#[test]
fn earlier_entry_wins_over_environment() {
    assert_parses(
        "FOO=from-file\nA=${FOO}",
        &[("FOO", Some("from-file")), ("A", Some("from-file"))],
    );
}

#[test]
fn single_quotes_are_expanded_too() {
    assert_parses("A='x${FOO}'", &[("A", Some("xenvfoo"))]);
}

#[test]
fn key_without_value_expands_empty() {
    assert_parses("F\nA=${F:-unused}", &[("F", None), ("A", Some(""))]);
}

#[test]
fn export_prefix() {
    assert_parses("export A=1", &[("A", Some("1"))]);
}

#[test]
fn quoted_key() {
    assert_parses("'my key'=v", &[("my key", Some("v"))]);
}

#[test]
fn comments() {
    assert_parses(
        "# comment\nA=1 # note\nB=a#b\nC= # empty\nD=#x",
        &[
            ("A", Some("1")),
            ("B", Some("a#b")),
            ("C", Some("")),
            ("D", Some("#x")),
        ],
    );
}

#[test]
fn double_quote_escapes() {
    assert_parses(
        "A=\"l1\\nl2\\t\\\"q\\\" \\\\ \\x\"",
        &[("A", Some("l1\nl2\t\"q\" \\ \\x"))],
    );
}

#[test]
fn single_quote_escapes() {
    assert_parses("A='it\\'s \\\\ \\n'", &[("A", Some("it's \\ \\n"))]);
}

#[test]
fn multiline_double_quoted() {
    assert_parses(
        "A=\"line1\nline2\"\nB=2",
        &[("A", Some("line1\nline2")), ("B", Some("2"))],
    );
}

#[test]
fn invalid_lines_are_skipped() {
    assert_parses(
        "BAD LINE\nA=1\n=x\nB=2",
        &[("A", Some("1")), ("B", Some("2"))],
    );
}

#[test]
fn unterminated_quote_is_skipped() {
    assert_parses("A=\"open\nB=2", &[("B", Some("2"))]);
}

#[test]
fn text_after_closing_quote_is_invalid() {
    assert_parses("A=\"x\" junk\nB=3", &[("B", Some("3"))]);
}

#[test]
fn bom_and_crlf() {
    assert_parses(
        "\u{feff}A=1\r\nB=\"x\r\ny\"\r\n",
        &[("A", Some("1")), ("B", Some("x\ny"))],
    );
}

#[test]
fn key_without_equals() {
    assert_parses("F", &[("F", None)]);
}

#[test]
fn whitespace_around_value() {
    assert_parses(
        "A=   value   \nB=",
        &[("A", Some("value")), ("B", Some(""))],
    );
}

#[test]
fn later_duplicate_wins_during_expansion() {
    assert_parses(
        "A=1\nA=${A}2\nB=${A}",
        &[("A", Some("1")), ("A", Some("12")), ("B", Some("12"))],
    );
}

#[test]
fn read_handles_real_file_missing_file_and_directory() {
    let directory =
        std::env::temp_dir().join(format!("restling-dotenv-test-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let path = directory.join(".env");
    std::fs::write(&path, "POSTGRES_PASSWORD=pa$word\n").unwrap();

    let file = read(&path, environment).unwrap();
    let missing = read(&directory.join("missing.env"), environment).unwrap();
    let not_a_file = read(&directory, environment).unwrap();
    std::fs::remove_dir_all(&directory).unwrap();

    assert_eq!(file, entries(&[("POSTGRES_PASSWORD", Some("pa$word"))]));
    assert!(missing.is_empty());
    assert!(not_a_file.is_empty());
}
