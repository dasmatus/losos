//! Which tools an assistant is offered, and which of its calls run.

use super::super::fixtures::Garden;
use super::super::mcp::Transport;
use super::*;
use alloc::vec;

fn registry(granted: &[&str]) -> Registry {
    Registry {
        entries: vec![McpEntry {
            slug: "notes".into(),
            display: "Notes".into(),
            transport: Transport::Stdio {
                command: "socat".into(),
                args: Vec::new(),
            },
            enabled: true,
            owner: "eva".into(),
            granted: granted.iter().map(|slug| String::from(*slug)).collect(),
        }],
    }
}

fn call(name: &str, arguments: &str) -> ToolCall {
    ToolCall {
        id: "a".into(),
        name: name.into(),
        arguments: arguments.into(),
    }
}

fn refusal(rights: Rights<'_>, name: &str, arguments: &str) -> String {
    rights.allow(&call(name, arguments)).unwrap_err()
}

#[test]
fn an_mcp_needs_a_grant_and_a_clearance() {
    let (plain, open) = (registry(&[]), registry(&["*"]));
    let gardener = Garden::gardener();
    let naming = Assistant {
        mcps: vec!["notes".into()],
        ..Garden::gardener()
    };
    let asleep = Assistant {
        enabled: false,
        ..naming.clone()
    };
    let read = json!({ "function": { "name": "mcp__notes__read" } });
    let internal = Visibility::Internal;
    for (assistant, registry, clearance, may) in [
        (Some(&gardener), &plain, internal, false),
        (Some(&naming), &plain, internal, true),
        (Some(&asleep), &plain, internal, false),
        (Some(&gardener), &open, internal, true),
        (Some(&gardener), &open, Visibility::Public, false),
        (None, &open, internal, false),
    ] {
        let rights = Rights {
            assistant,
            clearance,
            registry,
        };
        assert_eq!(rights.offers(&read), may);
        let ran = rights.allow(&call("mcp__notes__read", r#"{"id":1}"#));
        assert_eq!(ran.is_ok(), may);
        assert!(rights.offers(&Function::Search.definition()));
        assert!(!rights.offers(&json!({})));
    }
}

#[test]
fn a_call_is_refused_with_the_reason() {
    let registry = registry(&["*"]);
    let gardener = Garden::gardener();
    let rights = Rights {
        assistant: Some(&gardener),
        clearance: Visibility::Internal,
        registry: &registry,
    };
    assert!(refusal(rights, "mcp__notes__sudo", "{}").contains("never call sudo"));
    let on_disk = r#"{"path":"/home/notshared/x"}"#;
    assert!(refusal(rights, "mcp__notes__read", on_disk).contains("never touch"));
    assert!(refusal(rights, "mcp__ghost__read", "{}").contains("no enabled MCP"));
    assert!(refusal(rights, "dance", "{}").contains("no tool is called dance"));
    assert!(refusal(rights, "losos_search", "[1]").contains("not an object"));
    let own = rights.allow(&call("skill_list", "not json"));
    assert_eq!(own, Ok(ToolRun::Own(Function::SkillList, json!({}))));
}

#[test]
fn a_search_takes_a_few_words() {
    let terms = |query: &str| Rights::search_terms(&json!({ "query": query }));
    assert_eq!(terms(" tax  letter ").unwrap(), ["tax", "letter"]);
    assert_eq!(terms("a b c d e f g h i j").unwrap().len(), 8);
    assert!(terms("  ").is_err());
    assert!(Rights::search_terms(&json!({})).is_err());
}
