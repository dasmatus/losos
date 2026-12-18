use serde_json::{json, Value};

use super::BoxTool;

fn tool(name: &str, method: &str, path: &str, kind: &str, query: &[&str], raw: bool) -> BoxTool {
    let mut properties = serde_json::Map::new();
    let mut required = Vec::new();
    for part in path
        .split('/')
        .filter_map(|p| p.strip_prefix('{')?.strip_suffix('}'))
    {
        properties.insert(part.into(), json!({ "type": "string" }));
        required.push(json!(part));
    }
    for key in query {
        properties.insert((*key).into(), json!({ "type": "string" }));
    }
    if method != "GET" && method != "DELETE" {
        properties.insert("body".into(), json!({}));
    }
    if kind == "destructive" {
        properties.insert("confirm".into(), json!({ "const": name }));
        required.push(json!("confirm"));
    }
    BoxTool::from_listing(&json!({
        "name": name,
        "inputSchema": { "type": "object", "properties": properties, "required": required },
        "_meta": {
            "losos/method": method, "losos/path": path, "losos/kind": kind,
            "losos/query": query, "losos/rawBody": raw,
        },
    }))
    .unwrap()
}

#[test]
fn an_id_fills_its_segment_and_nothing_more() {
    let read = tool(
        "mail_read",
        "GET",
        "/api/mail/messages/{id}",
        "read",
        &[],
        false,
    );
    let call = read.call(&json!({ "id": "Ma1b-2_c" })).unwrap();
    assert_eq!(call.method, "GET");
    assert_eq!(call.path, "/api/mail/messages/Ma1b-2_c");
    assert_eq!(call.body, Value::Null);
    assert_eq!(call.confirm, None);
    for bad in ["../settings", "m1/html", "m1?x=1", "m 1", "", "..", "."] {
        assert!(read.call(&json!({ "id": bad })).is_err(), "{bad}");
    }
    assert!(read.call(&json!({})).is_err());
    assert!(read.call(&json!({ "id": 3 })).is_err());
}

#[test]
fn arguments_become_a_query_and_strangers_are_refused() {
    let find = tool(
        "cloud_files",
        "GET",
        "/api/cloud/files",
        "read",
        &["q", "path"],
        false,
    );
    let call = find.call(&json!({ "q": "tax 2025 & more" })).unwrap();
    assert_eq!(call.path, "/api/cloud/files?q=tax+2025+%26+more");
    let call = find
        .call(&json!({ "path": "/Documents/Á b", "q": "  " }))
        .unwrap();
    assert_eq!(call.path, "/api/cloud/files?path=%2FDocuments%2F%C3%81+b");
    assert_eq!(find.call(&Value::Null).unwrap().path, "/api/cloud/files");
    assert!(find.call(&json!({ "owner": "x" })).is_err());
    assert!(find.call(&json!(["q"])).is_err());
}

#[test]
fn a_body_is_json_or_the_raw_text_a_route_reads() {
    let post = tool("pictures_set", "POST", "/api/pictures", "write", &[], false);
    let call = post
        .call(&json!({ "body": { "blur": "strangers" } }))
        .unwrap();
    assert_eq!(call.body, json!({ "blur": "strangers" }));
    assert!(!call.raw);
    assert!(post.call(&json!({ "body": "blur" })).is_err());
    let apply = tool(
        "settings_apply",
        "POST",
        "/api/apply",
        "destructive",
        &[],
        true,
    );
    let call = apply
        .call(&json!({ "body": "{ }", "confirm": "settings_apply" }))
        .unwrap();
    assert_eq!(call.body, json!("{ }"));
    assert!(call.raw);
    assert!(apply
        .call(&json!({ "body": {}, "confirm": "settings_apply" }))
        .is_err());
}

#[test]
fn a_destructive_call_carries_its_own_name_as_the_confirmation() {
    let stop = tool(
        "tag_ask_stop",
        "DELETE",
        "/api/tag/asks/{id}",
        "destructive",
        &[],
        false,
    );
    let asked = json!({ "id": "a1", "confirm": "tag_ask_stop" });
    assert_eq!(
        stop.call(&asked).unwrap().confirm.as_deref(),
        Some("tag_ask_stop")
    );
    let unasked = stop.call(&json!({ "id": "a1" })).unwrap_err();
    assert!(unasked.contains("cannot be undone"), "{unasked}");
    assert!(stop.call(&json!({ "id": "a1", "confirm": "yes" })).is_err());
}

#[test]
fn a_listing_without_its_route_is_no_tool() {
    assert!(BoxTool::from_listing(&json!({ "name": "x" })).is_none());
    assert!(BoxTool::from_listing(&json!({ "name": "x", "_meta": {} })).is_none());
}
