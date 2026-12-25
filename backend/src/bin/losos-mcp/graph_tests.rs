//! Tests of what a GraphQL answer is taken for.

use serde_json::json;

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
    let graph = Graph::with("token");
    let body = json!({ "level": "private" });
    let request = graph.operation("tagClearanceSet", &body).unwrap();
    assert!(request.writes(), "{}", request.document());
    assert_eq!(
        *request.variables(),
        json!({ "input": { "level": "private" } })
    );
    let request = graph
        .operation("search", &json!({ "q": "tax", "x": 1 }))
        .unwrap();
    assert!(!request.writes());
    assert_eq!(*request.variables(), json!({ "q": "tax" }));
    assert!(graph.operation("noSuchField", &json!({})).is_none());
}

#[test]
fn a_write_without_an_answer_may_have_been_done() {
    let said = |write| Trouble::silent(write, "timed out").sentence();
    assert!(said(Some(28)).contains("check before trying again"));
    // Nobody listened, so nothing was sent; and a read changes nothing.
    assert!(!said(Some(7)).contains("unknown"));
    assert!(!said(None).contains("unknown"));
}
