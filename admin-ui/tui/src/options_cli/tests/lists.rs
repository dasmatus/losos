use super::*;

#[test]
fn enum_must_be_one_of_values() {
    let editor = Editor::Enum {
        values: vec!["last".into(), "private".into(), "public".into()],
    };
    assert_eq!(value_to_literal(&editor, "private").unwrap(), "\"private\"");
    assert_eq!(
        value_to_literal(&editor, "open").unwrap_err(),
        ValueError::NotOneOf(vec!["last".into(), "private".into(), "public".into()])
    );
}

#[test]
fn list_is_comma_separated_items_quoted_and_empty_is_empty_list() {
    let editor = Editor::List;
    assert_eq!(value_to_literal(&editor, "a,b").unwrap(), "[ \"a\" \"b\" ]");
    assert_eq!(
        value_to_literal(&editor, "a, b").unwrap(),
        "[ \"a\" \"b\" ]"
    );
    assert_eq!(value_to_literal(&editor, "a b").unwrap(), "[ \"a b\" ]");
    assert_eq!(value_to_literal(&editor, "").unwrap(), "[ ]");
    assert_eq!(value_to_literal(&editor, "   ").unwrap(), "[ ]");
    assert_eq!(list_literal(&[]), "[ ]");
    assert_eq!(
        list_literal(&["a".into(), "b c".into()]),
        "[ \"a\" \"b c\" ]"
    );
    assert_eq!(
        value_to_literal(&editor, "a\"b,c").unwrap(),
        "[ \"a\\\"b\" \"c\" ]"
    );
}

#[test]
fn nullable_accepts_null_or_the_inner_kind() {
    let editor = Editor::Nullable {
        inner: Box::new(Editor::Str {
            pattern: None,
            form: None,
        }),
    };
    assert_eq!(value_to_literal(&editor, "null").unwrap(), "null");
    assert_eq!(value_to_literal(&editor, "hello").unwrap(), "\"hello\"");
    let editor = Editor::Nullable {
        inner: Box::new(Editor::Int {
            min: None,
            max: None,
        }),
    };
    assert_eq!(value_to_literal(&editor, "null").unwrap(), "null");
    assert_eq!(value_to_literal(&editor, "3").unwrap(), "3");
    assert_eq!(value_to_literal(&editor, "x").unwrap_err(), ValueError::Int);
}

#[test]
fn opaque_is_refused_with_its_reason() {
    let editor = Editor::Opaque {
        reason: "package".into(),
    };
    assert_eq!(
        value_to_literal(&editor, "anything").unwrap_err(),
        ValueError::Opaque("package".into())
    );
}

#[test]
fn a_line_break_in_a_value_is_refused() {
    let str_kind = Editor::Str {
        pattern: None,
        form: None,
    };
    assert_eq!(
        value_to_literal(&str_kind, "a\nlosos.admin.x = true;").unwrap_err(),
        ValueError::Control
    );
    assert_eq!(
        value_to_literal(&Editor::List, "a,b\r").unwrap_err(),
        ValueError::Control
    );
}
