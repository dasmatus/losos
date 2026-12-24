//! Tests of the tools the box lists.

use serde_json::{json, Value};

use crate::catalogue::Listed;
use crate::request::Request;

fn listing(kind: &str) -> Value {
    json!({
        "name": "cloud_file",
        "inputSchema": { "type": "object", "required": ["id", "confirm"],
            "properties": { "id": {}, "path": {}, "input": {}, "confirm": {} } },
        "_meta": { "losos/document": "mutation { cloudFile }", "losos/kind": kind },
    })
}

#[test]
fn the_arguments_are_the_documents_variables() {
    let args = json!({ "id": "7", "path": "/a b", "input": { "x": 1 } });
    let request = Request::of(&listing("write"), &args).unwrap();
    assert_eq!(request.document, "mutation { cloudFile }");
    assert_eq!(request.variables, args);
    assert_eq!(request.confirm, None);
}

#[test]
fn a_destructive_call_needs_its_own_name_as_confirm() {
    let tool = listing("destructive");
    let refused = Request::of(&tool, &json!({ "id": "7" })).unwrap_err();
    assert!(refused.contains("cannot be undone"));
    let wrong = Request::of(&tool, &json!({ "id": "7", "confirm": "yes" }));
    assert!(wrong.is_err());
    let asked = Request::of(&tool, &json!({ "id": "7", "confirm": "cloud_file" })).unwrap();
    assert_eq!(asked.confirm.as_deref(), Some("cloud_file"));
    assert_eq!(asked.variables, json!({ "id": "7" }));
}

#[test]
fn unknown_and_missing_arguments_are_refused() {
    let tool = listing("write");
    let stranger = Request::of(&tool, &json!({ "id": "7", "other": 1 })).unwrap_err();
    assert!(stranger.contains("takes no argument other"), "{stranger}");
    let missing = Request::of(&tool, &json!({})).unwrap_err();
    assert!(missing.contains("needs id"), "{missing}");
    assert!(Request::of(&tool, &json!("7")).is_err());
}

#[test]
fn the_listing_leaves_out_the_servers_own_names() {
    let listed = Listed::of_tools(vec![json!({ "name": "tag_ask" }), json!({ "name": "me" })]);
    let names: Vec<_> = listed
        .listings(&["tag_ask"])
        .into_iter()
        .map(|t| t["name"].clone())
        .collect();
    assert_eq!(names, vec![json!("me")]);
    assert!(listed.named("me").is_some());
}
