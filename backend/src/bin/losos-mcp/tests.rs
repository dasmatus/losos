//! Tests of `losos-mcp`.

use losos_ctl::graph_text::GraphText;
use serde_json::json;

use crate::envelope::Envelope;
use crate::server::Server;
use crate::tools::{Kind, Reach, Tool};
use crate::verify::Written;

#[test]
fn the_manifest_covers_the_boxs_features() {
    let names: Vec<&str> = Tool::all().iter().map(|t| t.name).collect();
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
    for tool in Tool::all() {
        if tool.kind == Kind::Write && tool.name != "tag_ask" {
            assert!(!tool.verify.is_empty(), "{} verifies nothing", tool.name);
        }
    }
}

#[test]
fn every_field_is_one_of_the_boxs_and_takes_the_tools_arguments() {
    let operations = GraphText::operations();
    for tool in Tool::all() {
        let Reach::Field(field) = tool.reach else {
            continue;
        };
        let operation = operations.get(field);
        let operation = operation.unwrap_or_else(|| panic!("{}: no field {field}", tool.name));
        assert_eq!(operation.reads, tool.kind == Kind::Read, "{}", tool.name);
        let arguments = &operation.arguments;
        let taken = arguments["properties"].get("input").unwrap_or(arguments);
        let own = tool.schema["properties"].as_object();
        for name in own.into_iter().flat_map(serde_json::Map::keys) {
            let known = taken["properties"].get(name).is_some();
            assert!(known, "{}: {field} takes no {name}", tool.name);
        }
        for needed in taken["required"].as_array().unwrap() {
            let asked = tool.schema["required"].as_array();
            let asked = asked.is_some_and(|names| names.contains(needed));
            assert!(asked, "{}: {field} needs {needed}", tool.name);
        }
    }
}

#[test]
fn the_digest_is_canonical_and_short() {
    let a = json!({ "a": 1 });
    let b = json!({ "a": 1 });
    assert_eq!(Envelope::digest(&a), Envelope::digest(&b));
    assert!(Envelope::digest(&a).starts_with("sha256:"));
    assert_eq!(Envelope::digest(&a).len(), 7 + 64);
    let one = json!({ "a": 1 });
    let two = json!({ "a": 2 });
    assert_ne!(Envelope::digest(&one), Envelope::digest(&two));
}

#[test]
fn matched_takes_the_tools_own_entry() {
    let list = json!([ { "name": "a" }, { "name": "b" } ]);
    let name = json!("b");
    assert_eq!(
        Written::matched(&list, &[("name", &name)]).unwrap(),
        json!({ "name": "b" })
    );
    let name = json!("missing");
    assert!(Written::matched(&list, &[("name", &name)]).is_none());
    // No keys at all: the first entry, the tool's own whole answer.
    assert_eq!(
        Written::matched(&list, &[]).unwrap(),
        json!({ "name": "a" })
    );
}

#[test]
fn the_tools_list_is_one_answer() {
    let list = Server::new("").list();
    assert_eq!(list["tools"].as_array().unwrap().len(), Tool::all().len());
    assert_eq!(list["tools"][0]["name"], "box_status");
    assert!(list["tools"][0]["inputSchema"].is_object());
}

#[test]
fn an_empty_token_is_a_sentence_not_a_call() {
    let err = Server::new(" ").call("box_status", &json!({})).unwrap_err();
    assert!(err.contains("LOSOS_MCP_TOKEN"));
    let missing = Server::new("x").call("not_a_tool", &json!({})).unwrap_err();
    assert!(missing.contains("no such tool"));
}

#[test]
fn a_write_is_told_from_the_boxs_own_state() {
    let tools = Tool::all();
    let named = |name: &str| tools.iter().find(|tool| tool.name == name).unwrap();
    let state = json!({
        "clearance": "internal",
        "skills": [{ "slug": "tax", "display": "Tax" }],
        "jobs": [{ "id": "a1", "state": "stopped" }],
    });
    let written = |name: &str, args| {
        let (tool, answer) = (named(name), json!({ "ok": true }));
        let args: &serde_json::Value = &args;
        let written = Written {
            tool,
            args,
            answer,
            state: &state,
        };
        let outcome = written.outcome();
        (outcome.document, outcome.matched)
    };
    let kept = json!({ "slug": "tax", "display": "Tax" });
    assert_eq!(written("tag_skill", json!({ "slug": "tax" })), (kept, true));
    assert_eq!(
        written("tag_skill", json!({ "slug": "no" })),
        (json!({}), false)
    );
    assert_eq!(
        written("tag_clearance", json!({})),
        (json!("internal"), true)
    );
    assert_eq!(
        written("tag_stop", json!({ "id": "a1" })).0["state"],
        "stopped"
    );
}
