use alloc::vec::Vec;

use serde_json::{json, Value};

use super::Editor;

fn named<'a>(offers: &'a Value, name: &str) -> &'a Value {
    let offers = offers.as_array().expect("a list");
    let found = offers.iter().find(|offer| offer["label"] == name);
    found.expect("the word is offered")
}

#[test]
fn methods_are_offered_after_a_dot_with_places_to_fill_in() {
    let mut editor = Editor::started(true);
    editor.open("rule \"é😀\" { password.ha }");
    // The emoji is two units of UTF-16, as the protocol counts.
    let offers = editor.at("textDocument/completion", 0, 24);
    let has = named(&offers, "has");
    assert_eq!(has["kind"], 2);
    assert_eq!(has["insertTextFormat"], 2);
    assert_eq!(has["textEdit"]["newText"], "has(\"${1:word}\")");
    assert_eq!(has["textEdit"]["range"]["start"]["character"], 22);
    assert_eq!(has["textEdit"]["range"]["end"]["character"], 24);
    assert_eq!(has["documentation"], "passwordRules.word.has in sk");
    assert_eq!(has["detail"], "has(word: string | int | array) -> bool");
    assert_eq!(offers[0]["sortText"], "000");
}

#[test]
fn an_editor_without_places_to_fill_in_gets_the_name() {
    let mut editor = Editor::started(false);
    editor.open("let ours = 1;\nrule \"a\" { o }");
    let offers = editor.at("textDocument/completion", 1, 12);
    let ours = named(&offers, "ours");
    assert_eq!(ours["kind"], 6);
    assert_eq!(ours["documentation"], Value::Null);
    for offer in offers.as_array().expect("a list") {
        assert_eq!(offer["insertTextFormat"], 1);
        assert_eq!(offer["textEdit"]["newText"], offer["label"]);
    }
}

#[test]
fn nothing_is_offered_inside_a_text() {
    let mut editor = Editor::started(true);
    editor.open("rule \"pass\" { true }");
    assert_eq!(editor.at("textDocument/completion", 0, 9), json!([]));
}

#[test]
fn a_word_and_a_call_are_explained() {
    let mut editor = Editor::started(true);
    editor.open("rule \"a\" { password.sub_string(0, 4) == \"a\" }");
    let hover = editor.at("textDocument/hover", 0, 13);
    let text = hover["contents"]["value"].as_str().expect("a text");
    assert!(
        text.contains("password") && text.ends_with("passwordRules.word.password in sk"),
        "{text}"
    );
    assert_eq!(hover["range"]["start"]["character"], 11);
    assert_eq!(editor.at("textDocument/hover", 0, 6), Value::Null);

    let help = editor.at("textDocument/signatureHelp", 0, 34);
    assert_eq!(help["activeParameter"], 1);
    let signature = &help["signatures"][0];
    let label = signature["label"].as_str().expect("a text");
    let marked: Vec<&str> = signature["parameters"]
        .as_array()
        .expect("a list")
        .iter()
        .filter_map(|parameter| {
            let place = |end: usize| usize::try_from(parameter["label"][end].as_u64()?).ok();
            label.get(place(0)?..place(1)?)
        })
        .collect();
    assert_eq!(marked, ["start: int", "length: int"]);
    assert_eq!(editor.at("textDocument/signatureHelp", 0, 13), Value::Null);
}

#[test]
fn the_outline_lists_the_rules() {
    let mut editor = Editor::started(true);
    editor.open("rule \"One\" { true }\nrule \"\" { true }\nrule \"Two\" { true }");
    let outline = editor.at("textDocument/documentSymbol", 0, 0);
    let names: Vec<&Value> = outline
        .as_array()
        .expect("a list")
        .iter()
        .map(|rule| &rule["name"])
        .collect();
    assert_eq!(names, ["One", "Two"]);
    assert_eq!(outline[1]["location"]["range"]["start"]["line"], 2);
}

#[test]
fn a_space_asks_for_nothing_where_no_property_fits() {
    let mut editor = Editor::started(true);
    editor.open("rule \"a\" { password. }");
    assert_eq!(editor.typed(" ", 0, 20), json!([]));
    assert_eq!(editor.typed("-", 0, 20), json!([]));
    assert_ne!(editor.typed(".", 0, 20), json!([]));
}

#[test]
fn a_language_says_itself_where_a_space_opens_the_list() {
    let mut editor = Editor::started(true);
    editor.open("services:\n  web:\n    restart: \n    image: a \n");
    assert_ne!(editor.typed(" ", 2, 13), json!([]));
    assert_eq!(editor.typed(" ", 3, 13), json!([]));
}
