//! Tests for the database settings (reference: `tests/unit/core/test_database_timeout_config.py`
//! and the database rules of `core/config.py`).

use super::*;

const REQUIRED: [(&str, &str); 3] = [
    ("POSTGRES_USER", "test_user"),
    ("POSTGRES_PASSWORD", "synthetic-test-password"),
    ("POSTGRES_DB", "test_db"),
];

fn entries(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect()
}

fn with_required(extra: &[(&str, &str)]) -> Vec<(String, String)> {
    let mut all = entries(&REQUIRED);
    all.extend(entries(extra));
    all
}

fn load_environment(environment: Vec<(String, String)>) -> Result<DatabaseSettings, ConfigError> {
    Settings::from_sources(environment, Vec::new()).map(|settings| settings.database().clone())
}

#[test]
fn required_settings_and_defaults() {
    let settings = load_environment(with_required(&[])).unwrap();

    assert_eq!(settings.user(), "test_user");
    assert_eq!(settings.password().expose(), "synthetic-test-password");
    assert_eq!(settings.database(), "test_db");
    assert_eq!(settings.host(), "127.0.0.1");
    assert_eq!(settings.port(), 5432);
}

#[test]
fn database_timeout_defaults() {
    let settings = load_environment(with_required(&[])).unwrap();

    assert_eq!(settings.connect_timeout_seconds(), 3);
    assert_eq!(settings.pool_timeout_seconds(), 3);
    assert_eq!(settings.readiness_timeout_seconds(), 2);
}

#[test]
fn database_timeout_overrides() {
    let settings = load_environment(with_required(&[
        ("RESTLING_DATABASE_CONNECT_TIMEOUT_SECONDS", "7"),
        ("RESTLING_DATABASE_POOL_TIMEOUT_SECONDS", "4"),
        ("RESTLING_DATABASE_READINESS_TIMEOUT_SECONDS", "5"),
    ]))
    .unwrap();

    assert_eq!(settings.connect_timeout_seconds(), 7);
    assert_eq!(settings.pool_timeout_seconds(), 4);
    assert_eq!(settings.readiness_timeout_seconds(), 5);
}

#[test]
fn database_timeout_rejects_invalid_values() {
    let invalid = [
        ("RESTLING_DATABASE_CONNECT_TIMEOUT_SECONDS", "0"),
        ("RESTLING_DATABASE_CONNECT_TIMEOUT_SECONDS", "1"),
        ("RESTLING_DATABASE_CONNECT_TIMEOUT_SECONDS", "-1"),
        ("RESTLING_DATABASE_POOL_TIMEOUT_SECONDS", "0"),
        ("RESTLING_DATABASE_POOL_TIMEOUT_SECONDS", "-1"),
        ("RESTLING_DATABASE_READINESS_TIMEOUT_SECONDS", "0"),
        ("RESTLING_DATABASE_READINESS_TIMEOUT_SECONDS", "-1"),
        ("RESTLING_DATABASE_READINESS_TIMEOUT_SECONDS", "2147484"),
    ];

    for (name, value) in invalid {
        assert!(
            load_environment(with_required(&[(name, value)])).is_err(),
            "{name}={value} must be rejected"
        );
    }
}

#[test]
fn readiness_timeout_accepts_upper_bound() {
    let settings = load_environment(with_required(&[(
        "RESTLING_DATABASE_READINESS_TIMEOUT_SECONDS",
        "2147483",
    )]))
    .unwrap();

    assert_eq!(settings.readiness_timeout_seconds(), 2_147_483);
}

#[test]
fn port_must_be_in_range() {
    for value in ["0", "65536", "-1"] {
        assert!(load_environment(with_required(&[("POSTGRES_PORT", value)])).is_err());
    }
    let settings = load_environment(with_required(&[("POSTGRES_PORT", "5433")])).unwrap();
    assert_eq!(settings.port(), 5433);
}

#[test]
fn non_integer_and_empty_numbers_are_rejected() {
    for value in ["", "abc", "3.5"] {
        assert!(load_environment(with_required(&[("POSTGRES_PORT", value)])).is_err());
    }
}

#[test]
fn missing_required_settings_are_rejected() {
    for missing in ["POSTGRES_USER", "POSTGRES_PASSWORD", "POSTGRES_DB"] {
        let environment = entries(&REQUIRED)
            .into_iter()
            .filter(|(name, _)| name != missing)
            .collect();
        assert!(
            load_environment(environment).is_err(),
            "{missing} is required"
        );
    }
}

#[test]
fn empty_user_and_database_are_rejected_but_empty_password_is_allowed() {
    for name in ["POSTGRES_USER", "POSTGRES_DB"] {
        let environment = entries(&REQUIRED)
            .into_iter()
            .map(|(key, value)| {
                if key == name {
                    (key, String::new())
                } else {
                    (key, value)
                }
            })
            .collect();
        assert!(
            load_environment(environment).is_err(),
            "empty {name} must be rejected"
        );
    }

    let settings = load_environment(entries(&[
        ("POSTGRES_USER", "test_user"),
        ("POSTGRES_PASSWORD", ""),
        ("POSTGRES_DB", "test_db"),
    ]))
    .unwrap();
    assert_eq!(settings.password().expose(), "");
}

#[test]
fn names_are_case_insensitive() {
    let settings = load_environment(entries(&[
        ("postgres_user", "lower_user"),
        ("Postgres_Password", "synthetic-test-password"),
        ("POSTGRES_DB", "test_db"),
        ("restling_database_pool_timeout_seconds", "9"),
    ]))
    .unwrap();

    assert_eq!(settings.user(), "lower_user");
    assert_eq!(settings.pool_timeout_seconds(), 9);
}

#[test]
fn environment_takes_precedence_over_dotenv() {
    let dotenv: Vec<Entry> =
        with_required(&[("POSTGRES_PORT", "5433"), ("POSTGRES_HOST", "db.local")])
            .into_iter()
            .map(|(name, value)| (name, Some(value)))
            .collect();
    let environment = entries(&[("POSTGRES_PORT", "6000")]);

    let settings = Settings::from_sources(environment, dotenv).unwrap();
    let settings = settings.database();

    assert_eq!(settings.port(), 6000);
    assert_eq!(settings.host(), "db.local");
}

#[test]
fn unrelated_settings_are_ignored() {
    let settings = load_environment(with_required(&[("RESTLING_UNKNOWN_SETTING", "x")]));
    assert!(settings.is_ok());
}

#[test]
fn error_message_contains_no_input_values() {
    let error = load_environment(with_required(&[(
        "POSTGRES_PORT",
        "synthetic-sensitive-port",
    )]))
    .unwrap_err();

    assert_eq!(
        error.to_string(),
        "Invalid or incomplete server configuration. Check environment variables and .env."
    );
    assert!(!format!("{error:?}").contains("synthetic-sensitive-port"));
}

#[test]
fn debug_output_redacts_password() {
    let settings = load_environment(with_required(&[])).unwrap();
    let debug = format!("{settings:?}");

    assert!(!debug.contains("synthetic-test-password"));
    assert!(debug.contains("[REDACTED]"));
}

#[test]
fn dotenv_key_without_value_counts_as_absent() {
    let dotenv: Vec<Entry> = vec![("POSTGRES_HOST".to_owned(), None)];

    let settings = Settings::from_sources(with_required(&[]), dotenv).unwrap();
    let settings = settings.database();

    assert_eq!(settings.host(), "127.0.0.1");
}

#[test]
fn integers_accept_pydantic_spellings() {
    // Expected values produced by pydantic 2 (the reference's validator).
    let accepted = [
        ("5433", 5433),
        (" 5433 ", 5433),
        ("\t5433\n", 5433),
        ("\u{a0}5\u{a0}", 5),
        ("5_433", 5433),
        ("+5433", 5433),
        ("-5_4", -54),
        ("05433", 5433),
        ("5433.0", 5433),
        ("5433.00", 5433),
        ("1_000.0", 1000),
        ("+05.000", 5),
        ("-0.00", 0),
        ("0_0", 0),
    ];
    for (raw, expected) in accepted {
        assert_eq!(sources::parse_integer(raw), Some(expected), "{raw:?}");
    }
}

#[test]
fn integers_reject_other_spellings() {
    // Inputs rejected by pydantic 2 (the reference's validator).
    let rejected = [
        "",
        "  ",
        "+",
        "-",
        "+-5",
        "5__433",
        "_5433",
        "5433_",
        "-_5",
        "5433.",
        "5433.5",
        ".5",
        "1.0_0",
        "1._0",
        "1_.0",
        "1.00_",
        "5e3",
        "1E3",
        "0x10",
        "0b1",
        "5 433",
        " 1 . 0",
        "\u{1c}5",
        "\u{665}\u{664}",
    ];
    for raw in rejected {
        assert_eq!(sources::parse_integer(raw), None, "{raw:?}");
    }
}

#[test]
fn integer_spellings_apply_to_settings() {
    let settings = load_environment(with_required(&[
        ("POSTGRES_PORT", " 5_433.0 "),
        ("RESTLING_DATABASE_POOL_TIMEOUT_SECONDS", "+4"),
    ]))
    .unwrap();

    assert_eq!(settings.port(), 5433);
    assert_eq!(settings.pool_timeout_seconds(), 4);
}
