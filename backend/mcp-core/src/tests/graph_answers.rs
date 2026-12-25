//! What a GraphQL answer is taken for, and what curl printed.

use alloc::string::ToString;
use alloc::vec::Vec;

use losos_agents_core::patience::Patience;
use serde_json::{json, Value};

use super::fakes::FakeBox;
use crate::answer::Printed;
use crate::graph::Graph;
use crate::trouble::Trouble;

#[test]
fn an_answer_is_the_fields_own_value() {
    let answer = json!({ "data": { "whoami": { "name": "ada" } } });
    assert_eq!(Graph::unwrap(200, answer), Ok(json!({ "name": "ada" })));
}

#[test]
fn an_error_carries_the_routes_status_and_details() {
    let answer = json!({ "data": null, "errors": [{
        "message": "your AI tools only read", "path": ["mailSend"],
        "extensions": { "status": 403, "agents": true },
    }] });
    let refused = Trouble::Refused {
        code: 403,
        answer: json!({ "agents": true, "error": "your AI tools only read" }),
    };
    assert_eq!(refused.sentence(), "your AI tools only read");
    assert_eq!(Graph::unwrap(200, answer), Err(refused));
}

#[test]
fn an_error_of_the_document_is_a_bad_request() {
    let answer = json!({ "errors": [{ "message": "Unknown field" }] });
    let Err(Trouble::Refused { code, answer }) = Graph::unwrap(200, answer) else {
        panic!("an error was taken for an answer");
    };
    assert_eq!((code, &answer["error"]), (400, &json!("Unknown field")));
}

#[test]
fn a_refusal_before_the_document_keeps_its_status() {
    let refused = Graph::unwrap(401, json!({ "error": "sign in" })).unwrap_err();
    assert_eq!(refused.sentence(), "sign in");
    let page = Graph::unwrap(502, json!("<html>")).unwrap_err();
    assert_eq!(page.sentence(), "<html>");
    assert_eq!(
        Graph::unwrap(500, json!({})).unwrap_err().sentence(),
        "HTTP 500"
    );
}

#[test]
fn a_body_goes_in_whole_and_other_arguments_by_name() {
    let lososd = FakeBox::default();
    let request = |name, args| {
        let request = Graph::new(&lososd).operation(name, &args, Patience::Usual)?;
        let body: Value = serde_json::from_str(request.call().body()).unwrap();
        Ok::<_, Trouble>((request.writes(), body["variables"].clone()))
    };
    assert_eq!(
        request("tagClearanceSet", json!({ "level": "private" })),
        Ok((true, json!({ "input": { "level": "private" } })))
    );
    assert_eq!(
        request("search", json!({ "q": "tax", "x": 1 })),
        Ok((false, json!({ "q": "tax" })))
    );
    let none = request("noSuchField", json!({})).unwrap_err();
    assert_eq!(none.sentence(), "the box has no field noSuchField");
}

#[test]
fn a_write_without_an_answer_may_have_been_done() {
    let said = |write| Trouble::silent(write, "timed out").sentence();
    assert!(said(Some(28)).contains("check before trying again"));
    // Nobody listened, so nothing was sent; and a read changes nothing.
    assert!(!said(Some(7)).contains("unknown"));
    assert!(!said(None).contains("unknown"));
}

#[test]
fn what_curl_printed_is_a_code_and_an_answer() {
    let read = |stdout: &str| Printed::new(Some(0), stdout.into(), Vec::new()).read(false);
    assert_eq!(read("{\"a\":1}\n200"), Ok((200, json!({ "a": 1 }))));
    assert_eq!(read("a\nb\n502"), Ok((502, json!("a\nb"))));
    let none = read("").unwrap_err();
    assert_eq!(none.sentence(), "the box did not answer: no status");
}

#[test]
fn a_failed_curl_says_why_and_not_for_long() {
    let stderr = "x".repeat(300).into_bytes();
    let printed = Printed::new(None, Vec::new(), stderr);
    let why = printed.read(true).unwrap_err().sentence();
    assert_eq!(
        why,
        "the box did not answer: ".to_string() + &"x".repeat(200)
    );
}
