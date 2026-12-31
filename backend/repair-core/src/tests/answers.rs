//! Reading what OpenCode printed.

use alloc::string::ToString;

use serde_json::json;

use super::shown::wiki;
use crate::{Answer, Events, Heard, Kind, Shown};

#[test]
fn the_last_text_is_the_answer() {
    let output = "not json\n{\"type\":\"step_start\"}\n\
        {\"type\":\"tool_use\",\"part\":{\"tool\":\"websearch\",\"state\":{\"input\":{\"query\":\"x\"}}}}\n\
        {\"type\":\"text\",\"part\":{\"text\":\"first\"}}\n\
        {\"type\":\"text\",\"part\":{\"text\":\"second\"}}\n";
    assert_eq!(Events::new(output).heard(), Heard::Text("second".into()));
    assert_eq!(Events::new("").heard(), Heard::Silent);
    assert_eq!(
        Events::new("{\"type\":\"text\",\"part\":{\"text\":\" \"}}").heard(),
        Heard::Silent
    );
}

#[test]
fn a_limit_carries_its_time() {
    let limit = |message: &str, next: u64| {
        Events::new(&json!({ "type": "limit", "message": message, "next": next }).to_string())
            .heard()
    };
    assert_eq!(
        limit("Free usage exceeded, subscribe to Go", 1_798_716_586_250),
        Heard::Limited(Some(1_798_716_587))
    );
    assert_eq!(limit("Provider is overloaded", 5), Heard::Silent);
}

#[test]
fn any_other_tool_throws_the_answer_away() {
    for tool in ["bash", "read", "edit", "task", "market-order", "sudo"] {
        let output = [
            json!({ "type": "tool_use", "part": { "tool": tool } }).to_string(),
            json!({ "type": "text", "part": { "text": "{}" } }).to_string(),
        ]
        .join("\n");
        assert_eq!(
            Events::new(&output).heard(),
            Heard::Forbidden(tool.to_string())
        );
    }
    let hidden = json!({ "type": "tool_use", "part": {
        "tool": "invalid", "state": { "input": { "tool": "bash" } } } });
    assert_eq!(
        Events::new(&hidden.to_string()).heard(),
        Heard::Forbidden("bash".into())
    );
}

#[test]
fn an_answer_is_found_in_the_text_around_it() {
    let text = "Here it is:\n```json\n{\"cause\": \"service-2 got <value-1>\", \"sources\": \
        [\"https://hub.docker.com/_/postgres\", \"javascript:alert(1)\", \"http://x\"]}\n```\n";
    let answer = Answer::parse(text).unwrap();
    assert_eq!(answer.links(), ["https://hub.docker.com/_/postgres"]);
    let shown = Shown::of(Kind::App, &wiki(), &[]);
    assert_eq!(answer.told(shown.veil()), "novak-db got \u{2026}");
    assert!(Answer::parse("no").is_err() && Answer::parse("} {").is_err());
    assert!(Answer::parse(&"{".repeat(40_000)).is_err());
}
