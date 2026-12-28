//! A request is read and checked.

use alloc::vec;

use losos_widget::WidgetFile;
use serde_json::{json, Value};

use super::Given;
use crate::builder::{Limit, Request};

#[test]
fn a_request_is_a_description_and_maybe_a_widget_to_change() {
    let r = Request::parse(&json!({ "prompt": "  a clock \n", "lang": "sk" })).unwrap();
    assert_eq!(*r.prompt(), "a clock");
    assert_eq!(*r.lang(), "sk");
    assert_eq!(*r.base(), None);
    assert_eq!(*Request::parse(&Given::prompt("x")).unwrap().lang(), "en");

    let r = Request::parse(&json!({ "prompt": "bigger", "base": "<p>hi</p>" })).unwrap();
    assert_eq!(*r.base(), Some(vec![WidgetFile::entry("<p>hi</p>")]));
    let files = json!([{ "name": "index.html", "content": "<p>x</p>" }, { "name": "app.js", "content": "1" }]);
    let r = Request::parse(&json!({ "prompt": "bigger", "base": files })).unwrap();
    assert_eq!(r.base().as_ref().unwrap().len(), 2);
}

#[test]
fn a_request_the_builder_would_not_act_on_is_refused_with_a_sentence() {
    let refused = |doc: Value| Request::parse(&doc).unwrap_err().into_message();
    assert_eq!(refused(json!({})), "describe the widget you want");
    assert_eq!(
        refused(json!({ "kind": "app" })),
        "describe the app you want"
    );
    assert!(refused(json!({ "kind": "game", "prompt": "x" })).contains("widgets and apps"));
    assert!(refused(json!({ "kind": "app", "prompt": "x", "base": [] })).contains("not its source"));
    assert_eq!(
        refused(Given::prompt("   ")),
        "describe the widget you want"
    );
    assert!(
        refused(Given::prompt(&"x".repeat(Limit::PromptChars.value() + 1))).contains("longer than")
    );
    assert!(refused(Given::prompt("a\u{7}b")).contains("control character"));
    assert!(refused(json!({ "prompt": "x", "lang": "fr" })).contains("language"));
    assert!(
        refused(json!({ "prompt": "x", "base": [{ "name": "../x.html", "content": "a" }] }))
            .contains("not a file name")
    );
    let big = "x".repeat(Limit::BaseBytes.value() + 1);
    assert!(refused(json!({ "prompt": "x", "base": big })).contains("too large"));
    assert!(refused(json!({ "prompt": "x", "base": 3 })).contains("list of files"));
}
