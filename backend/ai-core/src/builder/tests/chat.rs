//! What the model is sent.

use alloc::vec;

use losos_widget::WidgetFile;
use serde_json::json;

use super::Given;
use crate::builder::{Config, Kind, Limit, Repair, Request};
use crate::writing::Writing;

#[test]
fn the_model_reads_the_request_and_the_widget_file_by_file() {
    let r = Request::build()
        .kind(Kind::Widget)
        .prompt("show the disk".into())
        .base(Some(vec![
            WidgetFile::entry("<div></div>"),
            WidgetFile::new("app.js".into(), "go()".into()),
        ]))
        .lang("de".into())
        .done();
    let text = r.message();
    assert!(
        text.starts_with("show the disk\n\nChange this widget"),
        "{text}"
    );
    assert!(
        text.contains("File: index.html\n```html\n<div></div>\n```\n"),
        "{text}"
    );
    assert!(text.contains("File: app.js\n```js\ngo()\n```\n"), "{text}");
    assert!(text.ends_with("\nWrite the summary in German."), "{text}");

    let config = Config::build()
        .url("http://127.0.0.1:11434".into())
        .model(Config::default_model().into())
        .context(8192)
        .try_wait(core::time::Duration::from_secs(1))
        .done();
    let body = config.chat_body(&r, None);
    assert_eq!(body["model"], Config::default_model());
    assert_eq!(body["stream"], true);
    assert_eq!(body["think"], false);
    assert_eq!(body["options"]["num_ctx"], 8192);
    assert_eq!(body["options"]["num_predict"], Limit::AnswerTokens.value());
    let messages = body["messages"].as_array().unwrap();
    // The system turn, three worked examples, the request.
    assert_eq!(messages.len(), 8);
    assert_eq!(messages[0]["role"], "system");
    assert!(messages[0]["content"]
        .as_str()
        .unwrap()
        .starts_with("You write widgets"));
    assert!(messages[0]["content"]
        .as_str()
        .unwrap()
        .ends_with(Writing::rule()));
    assert_eq!(messages[1]["role"], "user");
    assert_eq!(messages[2]["role"], "assistant");
    assert!(messages[2]["content"]
        .as_str()
        .unwrap()
        .starts_with("```html\n"));
    assert_eq!(messages[7]["content"], text);
}

#[test]
fn an_app_request_is_its_own_prompt_and_its_source_to_change() {
    let r = Request::parse(&json!({ "kind": "app", "prompt": "a to-do list", "base": "function App() {}", "lang": "sk" })).unwrap();
    assert_eq!(r.kind(), Kind::App);
    assert_eq!(
        *r.base(),
        Some(vec![WidgetFile::new(
            Kind::App.source_file().into(),
            "function App() {}".into()
        )])
    );
    let text = r.message();
    assert!(text.contains("Change this app"), "{text}");
    assert!(text.contains("```jsx\nfunction App() {}\n```\n"), "{text}");
    assert!(!text.contains("File:"), "one file needs no name: {text}");
    assert!(
        text.ends_with("Write the app's words and the summary in Slovak."),
        "{text}"
    );
    let config = Config::build()
        .url("http://127.0.0.1:1".into())
        .model("m".into())
        .context(1)
        .try_wait(core::time::Duration::from_secs(1))
        .done();
    let messages = config.chat_body(&r, None)["messages"]
        .as_array()
        .unwrap()
        .clone();
    assert!(messages[0]["content"]
        .as_str()
        .unwrap()
        .starts_with("You write small apps"));
    assert!(messages[2]["content"]
        .as_str()
        .unwrap()
        .starts_with("```jsx\n"));
}

#[test]
fn a_second_turn_shows_the_model_its_answer_and_what_is_wrong() {
    let config = Config::build()
        .url("http://127.0.0.1:11434".into())
        .model(Config::default_model().into())
        .context(Config::default_context())
        .try_wait(core::time::Duration::from_secs(1))
        .done();
    let r = Request::parse(&Given::prompt("a clock")).unwrap();
    let repair = Repair::new(
        "x".repeat(Limit::RepairChars.value() + 50),
        Kind::Widget.repair_note(&["one".into()], "a clock"),
    );
    let body = config.chat_body(&r, Some(&repair));
    let messages = body["messages"].as_array().unwrap();
    assert_eq!(messages.len(), 10);
    assert_eq!(messages[8]["role"], "assistant");
    assert_eq!(
        messages[8]["content"].as_str().unwrap().len(),
        Limit::RepairChars.value()
    );
    assert_eq!(
            messages[9]["content"],
            "Your widget has these mistakes:\n- one\nSend the whole widget again with them fixed, in the same shape: one ```html code block, then the Summary: line. It is still the widget for: a clock"
        );
    assert!(Kind::App
        .repair_note(&["two".into()], " a list\n")
        .ends_with(
        "one ```jsx code block, then the Name: and Summary: lines. It is still the app for: a list"
    ));
    assert!(Kind::App.loop_note().contains(".map"));
}
