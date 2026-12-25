use serde_json::{json, Value};

use super::Question;
use crate::envelope::Answer;

/// What a box's `body` under `status` comes to.
fn answered(status: u16, body: Value) -> Answer {
    let answer = Answer::build()
        .status(status)
        .body(body)
        .sealed(true)
        .done();
    Question::answered(answer).unwrap()
}

#[test]
fn a_query_is_fetched_and_a_mutation_is_posted() {
    let read = Question::new(
        "query($q: String) { search(q: $q) { a } }",
        json!({ "q": "a..b" }),
    );
    let call = read.fetched();
    assert_eq!((call.method().as_str(), call.body()), ("GET", &Value::Null));
    assert_eq!(
        *call.path(),
        "/api/graphql?query=query%28%24q%3A+String%29+%7B+search%28q%3A+%24q%29+%7B+a+%7D+%7D\
         &variables=%7B%22q%22%3A%22a%2E%2Eb%22%7D"
    );
    let write = Question::new("mutation { storageGrow { grew } }", Value::Null);
    let call = write.fetched();
    assert_eq!(
        (call.method().as_str(), call.path().as_str()),
        ("POST", "/api/graphql")
    );
    assert_eq!(
        *call.body(),
        json!({ "query": "mutation { storageGrow { grew } }" })
    );
}

#[test]
fn the_fields_value_is_the_answer() {
    let answer = answered(200, json!({ "data": { "storage": { "usedBytes": 3 } } }));
    assert!(answer.ok());
    assert_eq!(*answer.body(), json!({ "usedBytes": 3 }));
}

#[test]
fn a_refusal_has_its_routes_status_sentence_and_flags() {
    let body = json!({ "data": null, "errors": [{ "message": "no edge",
        "path": ["edgeStatus"], "extensions": { "edgeRequired": true, "status": 409 } }] });
    let answer = answered(200, body);
    assert_eq!(answer.status(), 409);
    assert_eq!(answer.error_text(), "no edge");
    assert_eq!(answer.body()["edgeRequired"], json!(true));
}

#[test]
fn an_error_of_the_api_itself_is_a_refusal_too() {
    let answer = answered(200, json!({ "errors": [{ "message": "unknown field" }] }));
    assert_eq!(
        (answer.status(), answer.error_text().as_str()),
        (400, "unknown field")
    );
    let answer = answered(401, json!({ "error": "sign in" }));
    assert_eq!(
        (answer.status(), answer.error_text().as_str()),
        (401, "sign in")
    );
}

#[test]
fn a_box_without_the_api_asks_for_an_update() {
    let missing = Answer::build()
        .status(404)
        .body(json!({ "error": "not found" }))
        .sealed(true)
        .done();
    assert_eq!(
        Question::answered(missing).unwrap_err().code(),
        "losos::box"
    );
}
