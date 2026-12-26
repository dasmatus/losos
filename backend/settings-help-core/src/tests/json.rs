use alloc::{string::String, vec::Vec};

use losos_editor_core::Language;

use super::Cursor;
use crate::JsonFile;

fn offered(marked: &str) -> (Vec<String>, String) {
    let (text, at) = Cursor::cut(marked);
    Cursor::offered(&JsonFile::new(text.clone()), &text, at)
}

fn flaws(text: &str) -> Vec<(String, String)> {
    Cursor::flaws(&JsonFile::new(text.into()), text)
}

#[test]
fn a_name_comes_from_the_objects_beside_it() {
    let (names, _) = offered(r#"[{"id": 1, "kind": "a"}, {"id": 2, |}]"#);
    assert_eq!(names, ["\"kind\""]);
    let (names, over) = offered(r#"[{"id": 1, "kind": "a"}, {"id": 2, "k|"}]"#);
    assert_eq!((names, over.as_str()), (["kind".into()].into(), "k"));
}

#[test]
fn names_of_other_places_stay_out() {
    let (names, _) = offered(r#"{"a": {"x": 1}, "b": {|}}"#);
    assert_eq!(names.len(), 0);
}

#[test]
fn a_value_comes_from_the_same_field_elsewhere() {
    let (names, _) = offered(r#"[{"kind": "big"}, {"kind": |}]"#);
    assert_eq!(names, ["\"big\"", "true", "false", "null"]);
    let (names, _) = offered(r#"[{"kind": "big"}, {"kind": "|"}]"#);
    assert_eq!(names, ["big"]);
}

#[test]
fn nothing_is_offered_after_a_value() {
    assert_eq!(offered(r#"{"a": "b"|}"#).0.len(), 0);
    assert_eq!(offered(r#"{"a": true |}"#).0.len(), 0);
}

#[test]
fn the_first_mistake_is_named_at_its_place() {
    let cases = [
        ("{\"a\": 1,}", "lastComma", ","),
        ("[1, 2,]", "lastComma", ","),
        ("{\"a\": 1 \"b\": 2}", "comma", "1"),
        ("{\"a\" 1}", "colon", "\"a\""),
        ("{a: 1}", "name", "a"),
        ("{\"a\": }", "value", "}"),
        ("{\"a\": yes}", "word", "yes"),
        ("{\"a\": \"b}", "quote", "\"b}"),
        ("{\"a\": [1}", "close", "}"),
        ("{\"a\": 1", "open", "{"),
        ("{} {}", "after", "{"),
    ];
    for (text, name, under) in cases {
        let found = flaws(text);
        let expected = (alloc::format!("settingsHelp.json.{name}"), under.into());
        assert_eq!(found, [expected], "{text}");
    }
}

#[test]
fn a_name_written_twice_is_a_warning() {
    let found = flaws(r#"[{"a": 1, "b": 2, "a": 3}, {"a": 4}]"#);
    assert_eq!(found, [("settingsHelp.json.twice".into(), "\"a\"".into())]);
}

#[test]
fn whatever_no_reader_takes_has_a_mistake() {
    let whole = r#"{"é": [1, -2.5e3, "a\"b", {"x": null}], "t": true}"#;
    assert_eq!(flaws(whole).len(), 0);
    for (end, _) in whole.char_indices().skip(1) {
        assert_eq!(flaws(&whole[..end]).len(), 1, "{}", &whole[..end]);
    }
    for text in ["\"\\q\"", "01", "[\"\t\"]", "nul", "{]", "}", ","] {
        assert_eq!(flaws(text).len(), 1, "{text}");
    }
}

#[test]
fn the_outline_names_the_outermost_fields() {
    let text = r#"{"a": {"x": 1}, "b": 2}"#;
    let parts = JsonFile::new(text.into()).parts();
    let names: Vec<&str> = parts.iter().map(|part| part.says().as_str()).collect();
    assert_eq!(names, ["a", "b"]);
    assert_eq!(parts[0].range().clone(), 1..14);
}
