use super::{Ask, Awaited};
use alloc::string::ToString as _;
use serde_json::json;

#[test]
fn a_question_is_one_line() {
    assert_eq!(Ask::Status.line(), "{\"execute\":\"query-status\"}\n");
}

#[test]
fn an_event_is_skipped_and_a_refusal_is_told() {
    let event = Awaited::Answer.read(r#"{"event":"RESUME"}"#);
    assert_eq!(event.expect("a message"), None);
    let greeting = Awaited::Greeting.read(r#"{"QMP":{}}"#);
    assert_eq!(greeting.expect("a message"), Some(json!({})));
    let why = Awaited::Answer.read(r#"{"error":{"desc":"no"}}"#);
    let why = why.expect_err("refused").to_string();
    assert_eq!(why, r#"QEMU says {"desc":"no"}"#);
    assert!(Awaited::Answer.read("hello").is_err());
}

#[test]
fn only_a_guest_that_runs_is_well() {
    assert!(Awaited::running(&json!({ "running": true })).is_ok());
    assert!(Awaited::running(&json!({ "running": false })).is_err());
    assert!(Awaited::running(&json!({})).is_err());
}
