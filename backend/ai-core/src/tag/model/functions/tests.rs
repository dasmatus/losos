//! The names and definitions a model is offered.

use super::*;

#[test]
fn tool_names_are_namespaced_and_split_back() {
    assert_eq!(McpTool::full_name("files", "read"), "mcp__files__read");
    let nested = McpTool {
        slug: "files".into(),
        tool: "nested__tool".into(),
    };
    assert_eq!(McpTool::named("mcp__files__nested__tool"), Some(nested));
    assert_eq!(McpTool::named("losos_search"), None);
    assert_eq!(McpTool::named("mcp__Bad__x"), None);
}

#[test]
fn an_mcp_schema_becomes_one_openai_function() {
    let schema = json!({
        "name": "echo", "description": "Say it back",
        "inputSchema": { "type": "object", "properties": { "text": { "type": "string" } } },
    });
    let function = McpTool::definition("fake", &schema).unwrap();
    assert_eq!(function["type"], "function");
    assert_eq!(function["function"]["name"], "mcp__fake__echo");
    assert_eq!(function["function"]["description"], "Say it back");
    assert_eq!(function["function"]["parameters"]["type"], "object");
    assert!(McpTool::definition("fake", &json!({ "name": "" })).is_none());
    assert!(McpTool::definition("fake", &json!({})).is_none());
}

#[test]
fn the_boxs_own_functions_are_known_by_their_names() {
    for function in [Function::Search].into_iter().chain(Function::read_only()) {
        assert_eq!(Function::named(function.name()), Some(function));
        let name = &function.definition()["function"]["name"];
        assert_eq!(name, function.name());
    }
    assert_eq!(Function::named("sudo"), None);
    let search = Function::Search.definition();
    assert_eq!(search["function"]["parameters"]["required"][0], "query");
}
