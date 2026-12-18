use serde_json::json;

use crate::catalogue::Listed;
use crate::request::Request;

fn listing(kind: &str, raw: bool) -> serde_json::Value {
    json!({
        "name": "cloud_file",
        "inputSchema": { "type": "object", "properties": {
            "id": {}, "path": {}, "body": {}, "confirm": {} }, "required": ["id"] },
        "_meta": { "losos/method": "POST", "losos/path": "/api/cloud/files/{id}",
            "losos/kind": kind, "losos/query": ["path"], "losos/rawBody": raw },
    })
}

#[test]
fn a_call_fills_the_path_and_query() {
    let tool = listing("write", false);
    let request = Request::of(
        &tool,
        &json!({ "id": "7", "path": "/a b", "body": { "x": 1 } }),
    );
    let request = request.unwrap();
    assert_eq!(request.path, "/api/cloud/files/7?path=%2Fa%20b");
    assert_eq!(request.body.as_deref(), Some(r#"{"x":1}"#));
    assert_eq!(request.confirm, None);
}

#[test]
fn a_path_argument_cannot_leave_its_segment() {
    let tool = listing("read", false);
    for bad in ["..", "a/b", "", "a?b"] {
        let refused = Request::of(&tool, &json!({ "id": bad })).err().unwrap();
        assert!(
            refused.contains("not one path segment") || refused.contains("needs"),
            "{bad}"
        );
    }
}

#[test]
fn a_destructive_call_needs_its_own_name_as_confirm() {
    let tool = listing("destructive", false);
    let refused = Request::of(&tool, &json!({ "id": "7" })).err().unwrap();
    assert!(refused.contains("cannot be undone"));
    let wrong = Request::of(&tool, &json!({ "id": "7", "confirm": "yes" }));
    assert!(wrong.is_err());
    let asked = Request::of(&tool, &json!({ "id": "7", "confirm": "cloud_file" })).unwrap();
    assert_eq!(asked.confirm.as_deref(), Some("cloud_file"));
}

#[test]
fn unknown_and_ill_shaped_arguments_are_refused() {
    let tool = listing("write", true);
    assert!(Request::of(&tool, &json!({ "id": "7", "other": 1 })).is_err());
    assert!(Request::of(&tool, &json!({ "id": "7", "body": { "x": 1 } })).is_err());
    let raw = Request::of(&tool, &json!({ "id": "7", "body": "text" })).unwrap();
    assert_eq!(raw.body.as_deref(), Some("text"));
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
