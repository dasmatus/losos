use super::*;

// ── literal conversion of every kind ──

#[test]
fn bool_accepts_true_false_on_off_yes_no() {
    for yes in ["true", "on", "yes", "TRUE", "On", "YES"] {
        assert_eq!(
            value_to_literal(&Editor::Bool, yes).unwrap(),
            "true",
            "{yes}"
        );
    }
    for no in ["false", "off", "no", "FALSE", "Off", "NO"] {
        assert_eq!(
            value_to_literal(&Editor::Bool, no).unwrap(),
            "false",
            "{no}"
        );
    }
    assert_eq!(
        value_to_literal(&Editor::Bool, "1").unwrap_err(),
        ValueError::Bool
    );
    assert_eq!(
        value_to_literal(&Editor::Bool, "").unwrap_err(),
        ValueError::Bool
    );
    assert_eq!(
        value_to_literal(&Editor::Bool, "y").unwrap_err(),
        ValueError::Bool
    );
}

#[test]
fn int_must_be_an_integer_within_min_max() {
    let editor = Editor::Int {
        min: Some(1),
        max: Some(100),
    };
    assert_eq!(value_to_literal(&editor, "14").unwrap(), "14");
    assert_eq!(value_to_literal(&editor, " 14 ").unwrap(), "14");
    assert_eq!(
        value_to_literal(&editor, "-3").unwrap_err(),
        ValueError::IntBetween(1, 100)
    );
    assert_eq!(
        value_to_literal(&editor, "101").unwrap_err(),
        ValueError::IntBetween(1, 100)
    );
    assert_eq!(
        value_to_literal(&editor, "1.5").unwrap_err(),
        ValueError::Int
    );
    assert_eq!(value_to_literal(&editor, "x").unwrap_err(), ValueError::Int);
    assert_eq!(value_to_literal(&editor, "").unwrap_err(), ValueError::Int);
    assert_eq!(
        value_to_literal(
            &Editor::Int {
                min: Some(50),
                max: None
            },
            "10"
        )
        .unwrap_err(),
        ValueError::IntAtLeast(50)
    );
    assert_eq!(
        value_to_literal(
            &Editor::Int {
                min: None,
                max: Some(100)
            },
            "1000"
        )
        .unwrap_err(),
        ValueError::IntAtMost(100)
    );
    assert_eq!(
        value_to_literal(
            &Editor::Int {
                min: None,
                max: None
            },
            "-5"
        )
        .unwrap(),
        "-5"
    );
}

#[test]
fn float_needs_a_decimal_point_and_accepts_1_writing_1_0() {
    assert_eq!(value_to_literal(&Editor::Float, "1").unwrap(), "1.0");
    assert_eq!(value_to_literal(&Editor::Float, "1.0").unwrap(), "1.0");
    assert_eq!(value_to_literal(&Editor::Float, "0.25").unwrap(), "0.25");
    assert_eq!(value_to_literal(&Editor::Float, "-2.5").unwrap(), "-2.5");
    assert_eq!(value_to_literal(&Editor::Float, "-1").unwrap(), "-1.0");
    assert_eq!(
        value_to_literal(&Editor::Float, "1.").unwrap_err(),
        ValueError::Float
    );
    assert_eq!(
        value_to_literal(&Editor::Float, ".5").unwrap_err(),
        ValueError::Float
    );
    assert_eq!(
        value_to_literal(&Editor::Float, "1e3").unwrap_err(),
        ValueError::Float
    );
    assert_eq!(
        value_to_literal(&Editor::Float, "nan").unwrap_err(),
        ValueError::Float
    );
    assert_eq!(
        value_to_literal(&Editor::Float, "inf").unwrap_err(),
        ValueError::Float
    );
    assert_eq!(
        value_to_literal(&Editor::Float, "x").unwrap_err(),
        ValueError::Float
    );
}

#[test]
fn str_is_plain_text_quoted_with_nix_string() {
    let editor = Editor::Str {
        pattern: None,
        form: None,
    };
    assert_eq!(value_to_literal(&editor, "hello").unwrap(), "\"hello\"");
    assert_eq!(value_to_literal(&editor, "a\"b").unwrap(), "\"a\\\"b\"");
    assert_eq!(value_to_literal(&editor, "a\\b").unwrap(), "\"a\\\\b\"");
    assert_eq!(value_to_literal(&editor, "").unwrap(), "\"\"");
    assert_eq!(nix_string("a\"b\\c"), "\"a\\\"b\\\\c\"");
}
