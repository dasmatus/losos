//! What a field's arguments come to once their variables are filled in.

use serde_json::{json, Value};

use super::Recorder;
use crate::Payload;

/// What `save` sends for this input, or the first error's message.
async fn sent(query: &str, variables: Value) -> Result<Value, String> {
    let recorder = Recorder::new(200, json!({ "mode": "a" }));
    let answer = recorder.ask(query, variables).await;
    if let Some(message) = answer["errors"][0]["message"].as_str() {
        assert!(recorder.calls.lock().unwrap().is_empty());
        return Err(message.to_string());
    }
    match recorder.only_call().payload() {
        Payload::Json(body) => Ok(body.clone()),
        other => panic!("{other:?}"),
    }
}

#[tokio::test]
async fn a_variable_without_a_value_leaves_its_place_out() {
    let ask = r#"mutation($size: Int) { save(input: { name: "x", size: $size }) { mode } }"#;
    let absent = sent(ask, json!({})).await;
    assert_eq!(absent, Ok(json!({ "name": "x" })));
    let null = sent(ask, json!({ "size": null })).await;
    assert_eq!(null, Ok(json!({ "name": "x", "size": null })));
    let ask = r#"mutation($size: Int = 3) { save(input: { name: "x", size: $size }) { mode } }"#;
    let default = sent(ask, json!({})).await;
    assert_eq!(default, Ok(json!({ "name": "x", "size": 3 })));
}

#[tokio::test]
async fn a_variable_without_a_value_hides_no_mistake() {
    for (input, message) in [
        (
            r#"{ name: "x", bogus: 1, size: $size }"#,
            "there is no input.bogus",
        ),
        ("{ name: 5, size: $size }", "input.name is not a String"),
        ("{ size: $size }", "input.name needs a value"),
    ] {
        let ask = format!("mutation($size: Int) {{ save(input: {input}) {{ mode }} }}");
        assert_eq!(sent(&ask, json!({})).await, Err(message.to_string()));
    }
}

#[tokio::test]
async fn one_value_where_a_list_belongs_is_a_list_of_it() {
    let ask = "mutation($in: SaveInput!) { save(input: $in) { mode } }";
    let one = sent(ask, json!({ "in": { "name": "x", "tags": "a" } })).await;
    assert_eq!(one, Ok(json!({ "name": "x", "tags": ["a"] })));
    let many = sent(ask, json!({ "in": { "name": "x", "tags": ["a", "b"] } })).await;
    assert_eq!(many, Ok(json!({ "name": "x", "tags": ["a", "b"] })));
}

#[tokio::test]
async fn an_input_is_an_object() {
    let ask = r#"mutation { save(input: "x") { mode } }"#;
    let refused = Err("input is not a SaveInput".to_string());
    assert_eq!(sent(ask, json!({})).await, refused);
}
