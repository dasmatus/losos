use super::*;
use serde_json::json;

fn entry() -> Value {
    json!({ "command": "/usr/bin/losos", "args": ["mcp"] })
}

#[test]
fn a_new_file_gets_the_objects_around_the_entry() {
    let out = upsert("", &["mcpServers"], "losos", &entry()).unwrap();
    assert_eq!(
        read(&out).unwrap(),
        json!({ "mcpServers": { "losos": entry() } })
    );
    assert!(out.ends_with("}\n"));
}

#[test]
fn comments_and_the_owners_own_entries_stay_byte_for_byte() {
    let text = r#"// Zed settings
{
    "theme": "One Dark", // the theme
    /* servers */
    "context_servers": {
        "mine": { "command": "mine" },
    },
    }
"#;
    let out = upsert(text, &["context_servers"], "losos", &entry()).unwrap();
    assert!(out.starts_with(
        "// Zed settings\n{\n    \"theme\": \"One Dark\", // the theme\n    /* servers */"
    ));
    assert!(out.contains(
        "\"mine\": { \"command\": \"mine\" },\n        \"losos\": {\n            \"command\""
    ));
    let v = read(&out).unwrap();
    assert_eq!(v["context_servers"]["losos"], entry());
    assert_eq!(v["context_servers"]["mine"], json!({"command": "mine"}));

    let back = remove(&out, &["context_servers"], "losos")
        .unwrap()
        .unwrap();
    assert_eq!(back, text);
}

#[test]
fn a_missing_container_is_made_in_the_file_style() {
    let text = "{\n\t\"editor.fontSize\": 14\n}\n";
    let out = upsert(text, &["mcp", "servers"], "losos", &entry()).unwrap();
    assert_eq!(
            out,
            "{\n\t\"editor.fontSize\": 14,\n\t\"mcp\": {\n\t\t\"servers\": {\n\t\t\t\"losos\": {\n\t\t\t\t\"command\": \"/usr/bin/losos\",\n\t\t\t\t\"args\": [\n\t\t\t\t\t\"mcp\"\n\t\t\t\t]\n\t\t\t}\n\t\t}\n\t}\n}\n"
        );
    assert_eq!(read(&out).unwrap()["mcp"]["servers"]["losos"], entry());
}

#[test]
fn an_entry_already_there_is_replaced_in_place() {
    let text = "{\"mcpServers\": {\"losos\": {\"command\": \"old\"}, \"b\": 1}}";
    let out = upsert(text, &["mcpServers"], "losos", &entry()).unwrap();
    let v = read(&out).unwrap();
    assert_eq!(v["mcpServers"]["losos"], entry());
    assert_eq!(v["mcpServers"]["b"], json!(1));
    assert!(out.ends_with(", \"b\": 1}}"));
}

#[test]
fn an_empty_container_and_one_holding_only_comments() {
    let out = upsert("{ \"servers\": {} }", &["servers"], "losos", &json!(1)).unwrap();
    assert_eq!(out, "{ \"servers\": {\n    \"losos\": 1\n  } }");
    let out = upsert(
        "{\"servers\": { // none yet\n}}",
        &["servers"],
        "losos",
        &json!(1),
    )
    .unwrap();
    assert_eq!(read(&out).unwrap(), json!({"servers": {"losos": 1}}));
    assert!(out.contains("// none yet"));
}

#[test]
fn removing_the_first_middle_last_and_only_member() {
    let text = "{\n  \"s\": {\n    \"a\": 1,\n    \"losos\": 2,\n    \"b\": 3\n  }\n}\n";
    assert_eq!(
        remove(text, &["s"], "losos").unwrap().unwrap(),
        "{\n  \"s\": {\n    \"a\": 1,\n    \"b\": 3\n  }\n}\n"
    );
    let text = "{\n  \"s\": {\n    \"a\": 1,\n    \"losos\": 2\n  }\n}\n";
    assert_eq!(
        remove(text, &["s"], "losos").unwrap().unwrap(),
        "{\n  \"s\": {\n    \"a\": 1\n  }\n}\n"
    );
    let text = "{\n  \"s\": {\n    \"losos\": 2,\n    \"a\": 1\n  }\n}\n";
    assert_eq!(
        remove(text, &["s"], "losos").unwrap().unwrap(),
        "{\n  \"s\": {\n    \"a\": 1\n  }\n}\n"
    );
    // The only member: the container it leaves empty goes with it,
    // unless something of the owner's is still in there.
    let text = "{\"s\": {\"losos\": 2}}";
    assert_eq!(remove(text, &["s"], "losos").unwrap().unwrap(), "{}");
    let text = "{\n  \"x\": 1,\n  \"s\": {\n    \"losos\": 2\n  }\n}\n";
    assert_eq!(
        remove(text, &["s"], "losos").unwrap().unwrap(),
        "{\n  \"x\": 1\n}\n"
    );
    let text = "{\n  \"s\": {\n    // mine\n    \"losos\": 2,\n  }\n}\n";
    assert_eq!(
        remove(text, &["s"], "losos").unwrap().unwrap(),
        "{\n  \"s\": {\n    // mine\n  }\n}\n"
    );
    assert_eq!(remove(text, &["s"], "other").unwrap(), None);
    assert_eq!(remove(text, &["t"], "losos").unwrap(), None);
}

#[test]
fn what_is_not_a_settings_object_is_refused() {
    assert!(upsert("[1, 2]", &["s"], "losos", &json!(1)).is_err());
    assert!(upsert("{\"s\": 1}", &["s"], "losos", &json!(1)).is_err());
    assert!(upsert("{\"a\": }", &["s"], "losos", &json!(1)).is_err());
    assert!(upsert("{} {}", &["s"], "losos", &json!(1)).is_err());
    assert!(read("{\"a\": /* never closed").is_err());
    assert_eq!(
        get("{\"s\": {\"losos\": [1]}}", &["s"], "losos").unwrap(),
        Some(json!([1]))
    );
    assert_eq!(get("{}", &["s"], "losos").unwrap(), None);
}

#[test]
fn strings_with_escapes_and_slashes_are_not_comments() {
    let text = r#"{"url": "https://x//y", "q": "a\"b /* c */", "s": {}}"#;
    let out = upsert(text, &["s"], "losos", &json!(1)).unwrap();
    let v = read(&out).unwrap();
    assert_eq!(v["url"], json!("https://x//y"));
    assert_eq!(v["q"], json!("a\"b /* c */"));
    assert_eq!(v["s"]["losos"], json!(1));
}
