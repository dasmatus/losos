use std::sync::{Arc, Mutex};

use serde_json::{json, Value};

use crate::{Answer, Asked, BadSchema, Call, Carried, Carrier, Schema};

mod bounds;
mod calls;
mod limits;
mod requests;
mod values;

/// Answers every call with one answer and writes the calls down.
#[derive(Clone)]
struct Recorder {
    answer: Answer,
    calls: Arc<Mutex<Vec<Call>>>,
}

impl Carrier for Recorder {
    fn carry(&self, call: Call) -> Carried {
        self.calls.lock().unwrap().push(call);
        let answer = self.answer.clone();
        Box::pin(async move { answer })
    }
}

impl Recorder {
    fn new(status: u16, body: Value) -> Recorder {
        Recorder {
            answer: Answer::new(status, body),
            calls: Arc::default(),
        }
    }

    async fn ask(&self, query: &str, variables: Value) -> Value {
        let asked = Asked::build()
            .query(query.to_string())
            .variables(variables)
            .operation_name(None)
            .done();
        let schema = Schema::parse(include_str!("tests/box.graphql")).unwrap();
        let response = schema.run(asked, Box::new(self.clone())).await;
        serde_json::to_value(response).unwrap()
    }

    fn only_call(&self) -> Call {
        let calls = self.calls.lock().unwrap();
        assert_eq!(calls.len(), 1, "{calls:?}");
        calls[0].clone()
    }
}

#[tokio::test]
async fn a_query_picks_fields_out_of_the_routes_json() {
    let state = json!({ "mode": "mesh", "free": 9_007_199_254_740_991_u64, "disks": [
        { "name": "sda", "extra": { "any": [1] } }, { "name": "sdb" },
    ]});
    let recorder = Recorder::new(200, state);
    let answer = recorder
        .ask(
            "{ now: boxState { mode free disks { name extra } } }",
            json!({}),
        )
        .await;
    assert_eq!(
        answer,
        json!({ "data": { "now": { "mode": "mesh", "free": 9_007_199_254_740_991_u64, "disks": [
            { "name": "sda", "extra": { "any": [1] } }, { "name": "sdb", "extra": null },
        ]}}})
    );
    assert_eq!(*recorder.only_call().target(), "/api/state");
}

#[tokio::test]
async fn a_refusal_keeps_its_sentence_its_status_and_its_flags() {
    let recorder = Recorder::new(409, json!({ "error": "no edge", "edgeRequired": true }));
    let answer = recorder.ask("{ boxState { mode } }", json!({})).await;
    assert_eq!(answer["data"], Value::Null);
    let error = &answer["errors"][0];
    assert_eq!(error["message"], "no edge");
    assert_eq!(error["path"], json!(["boxState"]));
    assert_eq!(
        error["extensions"],
        json!({ "edgeRequired": true, "status": 409 })
    );
}

#[tokio::test]
async fn a_missing_value_the_schema_promises_is_named() {
    let recorder = Recorder::new(200, json!({}));
    let answer = recorder.ask("{ boxState { mode } }", json!({})).await;
    assert_eq!(answer["errors"][0]["message"], "the answer has no mode");
    assert_eq!(answer["errors"][0]["path"], json!(["boxState", "mode"]));
}

#[tokio::test]
async fn one_request_calls_only_so_many_routes() {
    let recorder = Recorder::new(200, json!({ "mode": "a" }));
    let many: Vec<_> = (0..40)
        .map(|index| format!("alias{index}: boxState {{ mode }}"))
        .collect();
    let answer = recorder
        .ask(&format!("{{ {} }}", many.join(" ")), json!({}))
        .await;
    assert_eq!(recorder.calls.lock().unwrap().len(), 32);
    assert!(answer["errors"][0]["message"]
        .as_str()
        .unwrap()
        .starts_with("too many"));
}

#[tokio::test]
async fn fragments_that_double_or_never_end_are_refused_before_they_are_walked() {
    let levels = (0..60).map(|level| {
        let next = level + 1;
        format!("fragment f{level} on Query {{ ...f{next} ...f{next} }}")
    });
    let levels: Vec<_> = levels.collect();
    let doubling = format!(
        "{{ ...f0 }} {} fragment f60 on Query {{ boxState {{ mode }} }}",
        levels.join(" ")
    );
    let endless = "{ boxState { mode } } fragment f on Query { ...f ...f }".to_string();
    for query in [doubling, endless] {
        let recorder = Recorder::new(200, json!({ "mode": "a" }));
        let answer = recorder.ask(&query, json!({})).await;
        assert_eq!(
            answer["errors"][0]["message"],
            "the query asks for too much"
        );
        assert_eq!(recorder.calls.lock().unwrap().len(), 0);
    }
}

#[test]
fn a_root_field_needs_a_route_of_its_kind() {
    for text in [
        "type Query { a: String }",
        "type Query { a: String @route(is: \"POST /a\") }",
        "type Query { a: String @route(is: \"GET a\") }",
        "type Query { a: String @route(is: \"GET /a/{id}\") }",
        "type Query { a(id: String): String @route(is: \"GET /a/{id}.json\") }",
        "type Query { a(ids: [String!]): String @route(is: \"GET /a\") }",
        "type Query { a(input: In): String @route(is: \"GET /a\") } input In { b: Int }",
    ] {
        let refused = Schema::parse(text).err();
        assert!(
            matches!(refused, Some(BadSchema::NoRoute(_))),
            "{refused:?}"
        );
    }
}

#[test]
fn a_service_may_have_nothing_to_write() {
    let text = "type Query { a: String @route(is: \"GET /a\") }";
    assert_eq!(Schema::parse(text).unwrap().routes().len(), 1);
}

#[test]
fn what_the_schema_would_not_hold_is_refused() {
    let route = "@route(is: \"GET /a\")";
    for text in [
        format!("type Query {{ a: Int {route} a: Int {route} }}"),
        format!("type Query {{ a: B {route} }} type B {{ c: Int c: Int }}"),
        format!("type Query {{ a(b: Int, b: Int): Int {route} }}"),
        format!("type Query {{ a: Int {route} }} input B {{ c: Int c: Int }}"),
    ] {
        let refused = Schema::parse(&text).err();
        assert!(matches!(refused, Some(BadSchema::Twice(_))), "{refused:?}");
    }
    for text in [
        format!("type Query {{ a(b: Int = 3): Int {route} }}"),
        format!("type Query {{ a: B {route} }} type B {{ c(d: Int): Int }}"),
        format!("type Query {{ a: Int {route} }} input B {{ c: Int = 1 }}"),
    ] {
        let refused = Schema::parse(&text).err();
        assert!(
            matches!(refused, Some(BadSchema::Dropped(_))),
            "{refused:?}"
        );
    }
}
