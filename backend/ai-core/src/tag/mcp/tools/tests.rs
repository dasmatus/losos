use super::*;

#[test]
fn a_list_keeps_only_named_tools_and_plain_text() {
    let answer = json!({ "tools": [
        { "name": "echo", "description": "Say\u{7} it", "inputSchema": { "type": "object" } },
        { "name": "", "description": "nameless" },
        { "name": "bare", "inputSchema": 7 },
    ] });
    let tools = ToolList::read(&answer).unwrap();
    assert_eq!(tools.len(), 2);
    assert_eq!(tools[0]["description"], "Say it");
    assert_eq!(tools[1]["inputSchema"], json!({}));
    assert!(ToolList::read(&json!({})).is_err());
}

#[test]
fn a_call_takes_an_object_or_nothing() {
    let params = |name, arguments: Value| {
        ToolAsk {
            name,
            arguments: &arguments,
        }
        .params()
    };
    let empty = json!({ "name": "echo", "arguments": {} });
    assert_eq!(params("echo", Value::Null), Ok(empty));
    assert!(params("echo", json!([1])).is_err());
    assert!(params("", json!({})).is_err());
    assert!(params("a\nb", json!({})).is_err());
}

#[test]
fn only_text_is_taken_and_an_error_is_none() {
    let content = json!([
        { "type": "image", "data": "x" },
        { "type": "text", "text": "po" },
        { "type": "text", "text": "ng" },
    ]);
    let answer = |failed: bool, content: Value| {
        ToolAnswer::text(&json!({ "content": content, "isError": failed }))
    };
    assert_eq!(answer(false, content.clone()), Ok("pong".into()));
    assert!(answer(true, content).is_err());
    assert!(answer(false, json!([])).is_err());
    assert!(ToolAnswer::text(&json!({})).is_err());
    let long = json!([{ "type": "text", "text": "x".repeat(9_000) }]);
    assert_eq!(answer(false, long).unwrap().len(), 8_000);
}
