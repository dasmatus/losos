//! Tests of `losos-mcp`.

use super::*;

#[test]
fn the_manifest_covers_the_boxs_features() {
    let names: Vec<&str> = tools().iter().map(|t| t.name).collect();
    for wanted in [
        "box_status",
        "me",
        "cloud_search",
        "cloud_files",
        "repos_list",
        "repos_search",
        "mail_mailboxes",
        "mail_search",
        "tag_view",
        "tag_ask",
        "statistics",
        "apps_list",
        "logs_recent",
        "problems_list",
        "tag_area",
        "tag_assistant",
        "tag_skill",
        "tag_clearance",
        "tag_stop",
        "mcp_install",
        "mcp_list",
        "mcp_remove",
        "store_installed_services",
        "skill_list",
    ] {
        assert!(names.contains(&wanted), "{wanted} missing");
    }
    // Writes that verify themselves name at least one key, but the
    // ask, whose own receipt is the id, is the exception.
    for tool in tools() {
        if tool.kind == Kind::Write && tool.name != "tag_ask" {
            assert!(!tool.verify.is_empty(), "{} verifies nothing", tool.name);
        }
    }
}

#[test]
fn a_fill_is_one_segment_and_described() {
    let args = json!({ "q": "tax 2025 ", "mailbox": "INBOX", "id": "0f44e3eb" });
    assert_eq!(
        fill("/api/search?q=$q", &args).unwrap(),
        "/api/search?q=tax%202025%20"
    );
    assert_eq!(
        fill("/api/mail/messages?mailbox=$mailbox&q=$q", &args).unwrap(),
        "/api/mail/messages?mailbox=INBOX&q=tax%202025%20"
    );
    assert!(fill("/api/x/$missing", &args).is_err());
    let sneaky = json!({ "segment": "../../etc" });
    assert!(fill("/api/x/$segment", &sneaky).is_err());
    let fine = json!({ "segment": "inbox" });
    assert_eq!(
        fill("/api/mail/messages/$segment", &fine).unwrap(),
        "/api/mail/messages/inbox"
    );
    // tag_stop's id rides its route: it must not change the path's
    // own segments.kilometers
    let ids = json!({ "id": "abc123" });
    assert_eq!(
        fill("/api/tag/asks/$id", &ids).unwrap(),
        "/api/tag/asks/abc123"
    );
}

#[test]
fn the_digest_is_canonical_and_short() {
    let a = json!({ "a": 1 });
    let b = json!({ "a": 1 });
    assert_eq!(digest(&a), digest(&b));
    assert!(digest(&a).starts_with("sha256:"));
    assert_eq!(digest(&a).len(), 7 + 64);
    let one = json!({ "a": 1 });
    let two = json!({ "a": 2 });
    assert_ne!(digest(&one), digest(&two));
}

#[test]
fn matched_takes_the_tools_own_entry() {
    let list = json!([ { "name": "a" }, { "name": "b" } ]);
    let keys = vec![("name".to_string(), json!("b"))];
    assert_eq!(matched(&list, &keys).unwrap(), json!({ "name": "b" }));
    let keys = vec![("name".to_string(), json!("missing"))];
    assert!(matched(&list, &keys).is_none());
    // No keys at all: the first entry, the tool's own whole answer.
    assert_eq!(matched(&list, &[]).unwrap(), json!({ "name": "a" }));
}

#[test]
fn the_tools_list_is_one_answer() {
    let list = tool_list("");
    assert_eq!(list["tools"].as_array().unwrap().len(), tools().len());
    assert_eq!(list["tools"][0]["name"], "box_status");
    assert!(list["tools"][0]["inputSchema"].is_object());
}

#[test]
fn an_empty_token_is_a_sentence_not_a_call() {
    let err = tool_call("box_status", &json!({}), " ").unwrap_err();
    assert!(err.contains("LOSOS_MCP_TOKEN"));
    let missing = tool_call("not_a_tool", &json!({}), "x").unwrap_err();
    assert!(missing.contains("no such tool"));
}
