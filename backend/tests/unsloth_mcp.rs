//! The Unsloth ⇄ MCP bridge: registry validation, namespaced tool
//! generation, a real stdio round trip with a fake MCP, and the bounded
//! tool-call dispatch that feeds `role: "tool"` answers back into chat.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use losos_ai_core::tag::model::McpTool;
use losos_ai_core::tag::tool_loop::ToolLoop;
use losos_ctl::tag::mcps::{self, Dns, McpEntry, Registry, Transport};
use losos_ctl::tag::queue::{self, Dispatch};
use losos_ctl::tag::unsloth::{self, Reply, ToolCall};
use losos_ctl::tag::{Assistant, Tag, Visibility};
use serde_json::{json, Value};

#[path = "unsloth_mcp/registry.rs"]
mod registry;

/// A temporary directory unique to this process and test.
fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("losos-unsloth-mcp-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn http_entry(slug: &str, url: &str) -> McpEntry {
    McpEntry {
        slug: slug.into(),
        display: "Remote".into(),
        transport: Transport::Http { url: url.into() },
        enabled: true,
        owner: "eva".into(),
        granted: Vec::new(),
    }
}

/// `Transport::Http` accepts only local/self-hosted endpoints, proven at
/// registration and again after DNS resolution; the validated resolved
/// address is pinned for curl (`host:port:ip`) so DNS cannot rebind.
#[test]
fn http_transport_is_local_self_hosted_only_and_pinned() {
    // A public hosted https endpoint is rejected.
    assert!(mcps::resolve_local("https://mcp.example.org/mcp").is_err());
    assert!(mcps::resolve_local("https://example.org/mcp").is_err());
    // A hostname whose DNS-resolved address is public is rejected,
    // even though the name itself is not an IP literal.
    assert!(mcps::resolve_local("http://example.org/mcp").is_err());
    assert!(mcps::resolve_local("http://example.com/").is_err());
    // Userinfo, non-http(s) schemes and control characters stay rejected.
    assert!(mcps::resolve_local("http://user:pass@127.0.0.1/mcp").is_err());
    assert!(mcps::resolve_local("http://user@127.0.0.1/mcp").is_err());
    assert!(mcps::resolve_local("file:///etc/passwd").is_err());
    assert!(mcps::resolve_local("http://127.0.0.1/mcp\nX").is_err());
    // Loopback and private-address endpoints are accepted and pinned.
    assert_eq!(
        mcps::resolve_local("http://127.0.0.1:9999/mcp").unwrap(),
        "127.0.0.1:9999:127.0.0.1"
    );
    assert!(mcps::resolve_local("http://[::1]:9999/mcp")
        .unwrap()
        .starts_with("[::1]:9999:"));
    assert!(mcps::resolve_local("http://localhost:9999/mcp").is_ok());
    assert!(mcps::resolve_local("http://app.localhost:9999/mcp").is_ok());
    assert!(mcps::resolve_local("http://10.0.0.5/mcp")
        .unwrap()
        .starts_with("10.0.0.5:"));
    assert!(mcps::resolve_local("http://192.168.1.4/mcp").is_ok());
    assert!(mcps::resolve_local("http://169.254.10.20/mcp").is_ok());
    assert!(mcps::resolve_local("http://[fc00::1]/mcp").is_ok());
    assert!(mcps::resolve_local("http://[fe80::1]/mcp").is_ok());
    // Not local at all.
    assert!(mcps::resolve_local("http://0.0.0.0/mcp").is_err());
    assert!(mcps::resolve_local("http://8.8.8.8/mcp").is_err());
    assert!(mcps::resolve_local("http://[2001:4860:4860::8888]/mcp").is_err());
}

/// A real MCP server on stdin/stdout, as a script the test writes. Its
/// arguments are empty: the persisted entry holds only a command path.
fn fake_mcp(dir: &Path) -> McpEntry {
    use std::os::unix::fs::PermissionsExt;
    let script = dir.join("fake-mcp");
    std::fs::write(
        &script,
        r#"#!/bin/sh
while IFS= read -r line; do
  case "$line" in
    *initialize*) printf '%s\n' '{"jsonrpc":"2.0","id":1,"result":{"protocolVersion":"2024-11-05","capabilities":{"tools":{}},"serverInfo":{"name":"fake","version":"1"}}}' ;;
    *tools/list*) printf '%s\n' '{"jsonrpc":"2.0","id":2,"result":{"tools":[{"name":"echo","description":"Say it back","inputSchema":{"type":"object","properties":{"text":{"type":"string"}}}}]}}' ;;
    *tools/call*echo*) printf '%s\n' '{"jsonrpc":"2.0","id":2,"result":{"content":[{"type":"text","text":"pong"}],"isError":false}}' ;;
    *tools/call*) printf '%s\n' '{"jsonrpc":"2.0","id":2,"result":{"content":[{"type":"text","text":"no such tool"}],"isError":true}}' ;;
  esac
done
"#,
    )
    .unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    McpEntry {
        slug: "fake".into(),
        display: "Fake".into(),
        transport: Transport::Stdio {
            command: script.to_string_lossy().into_owned(),
            args: vec![],
        },
        enabled: true,
        owner: "eva".into(),
        granted: Vec::new(),
    }
}

#[test]
fn a_fake_stdio_mcp_answers_tools_list_and_tools_call() {
    let dir = temp_dir("stdio");
    let entry = fake_mcp(&dir);
    entry.checked(&Dns::lookup).unwrap();
    let tools = mcps::list_tools(&entry).unwrap();
    assert_eq!(tools.len(), 1);
    assert_eq!(tools[0]["name"], "echo");
    assert_eq!(tools[0]["inputSchema"]["type"], "object");
    let answer = mcps::call_tool(&entry, "echo", &json!({ "text": "hi" })).unwrap();
    assert_eq!(answer, "pong");
    // A tool that does not exist is refused by the server, not invented.
    assert!(mcps::call_tool(&entry, "not_a_tool", &json!({})).is_err());
}

#[test]
fn namespaced_tools_are_built_from_the_registry_and_read_only_features() {
    let dir = temp_dir("names");
    let entry = fake_mcp(&dir);
    let mut registry = Registry::default();
    registry.install("eva", false, entry, &Dns::lookup).unwrap();
    let tools = unsloth::local_tools_for(&registry);
    let names: Vec<&str> = tools
        .iter()
        .map(|t| t["function"]["name"].as_str().unwrap())
        .collect();
    assert_eq!(names[0], "losos_search");
    assert!(names.contains(&"mcp__fake__echo"), "{names:?}");
    for read_only in ["store_installed_services", "tag_config", "skill_list"] {
        assert!(names.contains(&read_only), "{names:?}");
    }
    assert_eq!(
        McpTool::named("mcp__fake__echo"),
        Some(McpTool {
            slug: "fake".into(),
            tool: "echo".into()
        })
    );
    assert_eq!(McpTool::named("losos_search"), None);
    assert!(McpTool::definition("fake", &json!({})).is_none());

    // A disabled entry advertises nothing.
    registry.entries[0].enabled = false;
    let disabled_tools = unsloth::local_tools_for(&registry);
    let names: Vec<&str> = disabled_tools
        .iter()
        .map(|t| t["function"]["name"].as_str().unwrap())
        .collect();
    assert!(!names.iter().any(|n| n.starts_with("mcp__")));
}

#[test]
fn a_tool_call_round_trip_feeds_tool_results_back_into_chat() {
    let dir = temp_dir("dispatch");
    let tag = Tag::new(dir.join("tag.json"));
    let assistant = Assistant {
        slug: "gardener".into(),
        display: "Gardener".into(),
        prompt: String::new(),
        clearance: Visibility::Internal,
        owner: "eva".into(),
        enabled: true,
        minted: false,
        mcps: vec!["fake".into()],
        model: String::new(),
        color: String::new(),
        icon: String::new(),
    };
    let ctx = Dispatch {
        tag: &tag,
        assistant: Some(&assistant),
        person: "eva",
        rooms: &[],
        clearance: Visibility::Internal,
    };
    let mut registry = Registry::default();
    registry
        .install("eva", false, fake_mcp(&dir), &Dns::lookup)
        .unwrap();
    let tools = unsloth::local_tools_for(&registry);
    let calls: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
    let seen = calls.clone();
    let mut turn = 0u8;

    let reply = queue::tool_loop(
        &|_| {},
        ToolLoop::usual_rounds(),
        &tools,
        vec![json!({ "role": "user", "content": "say it back" })],
        &ctx,
        &registry,
        |messages, _offered, _say| {
            seen.lock().unwrap().push(json!({ "messages": messages }));
            turn += 1;
            if turn == 1 {
                Ok(Reply {
                    tool_calls: vec![
                        ToolCall {
                            id: "a".into(),
                            name: "mcp__fake__echo".into(),
                            arguments: r#"{"text":"hi"}"#.into(),
                        },
                        ToolCall {
                            id: "b".into(),
                            name: "mcp__ghost__missing".into(),
                            arguments: "{}".into(),
                        },
                        ToolCall {
                            id: "c".into(),
                            name: "losos_search".into(),
                            arguments: r#"{"query":"hi"}"#.into(),
                        },
                        ToolCall {
                            id: "d".into(),
                            name: "skill_list".into(),
                            arguments: "{}".into(),
                        },
                    ],
                    ..Reply::default()
                })
            } else {
                Ok(Reply {
                    answer: "done".into(),
                    ..Reply::default()
                })
            }
        },
    )
    .unwrap();
    assert_eq!(reply.answer, "done");
    let seen = calls.lock().unwrap();
    assert_eq!(seen.len(), 2, "one tool round and one answer round");
    let messages = seen[1]["messages"].as_array().unwrap();
    let roles: Vec<&str> = messages
        .iter()
        .map(|m| m["role"].as_str().unwrap())
        .collect();
    assert_eq!(roles, ["user", "assistant", "tool", "tool", "tool", "tool"]);
    assert_eq!(messages[2]["content"], "pong");
    assert!(messages[3]["content"]
        .as_str()
        .unwrap()
        .contains("could not run"));
    // The search honoured the assistant's clearance and the skills came
    // back as prose data, not callable functions.
    assert!(messages[4]["content"].as_str().unwrap().contains("hits"));
    let skills: Value = serde_json::from_str(messages[5]["content"].as_str().unwrap()).unwrap();
    assert!(skills["skills"].as_array().unwrap().len() >= 4);
}

#[test]
fn tool_rounds_are_bounded() {
    let dir = temp_dir("bounded");
    let tag = Tag::new(dir.join("tag.json"));
    let assistant = Assistant {
        slug: "gardener".into(),
        display: "Gardener".into(),
        prompt: String::new(),
        clearance: Visibility::Internal,
        owner: "eva".into(),
        enabled: true,
        minted: false,
        mcps: vec![],
        model: String::new(),
        color: String::new(),
        icon: String::new(),
    };
    let ctx = Dispatch {
        tag: &tag,
        assistant: Some(&assistant),
        person: "eva",
        rooms: &[],
        clearance: Visibility::Internal,
    };
    let seen: Arc<Mutex<Vec<usize>>> = Arc::new(Mutex::new(Vec::new()));
    let counted = seen.clone();
    let mut turns = 0u8;
    let reply = queue::tool_loop(
        &|_| {},
        2,
        &[],
        vec![json!({ "role": "user", "content": "again" })],
        &ctx,
        &Registry::default(),
        |_messages, offered, _say| {
            counted.lock().unwrap().push(offered.len());
            turns += 1;
            Ok(Reply {
                answer: format!("answer {turns}"),
                tool_calls: vec![ToolCall {
                    id: format!("t{turns}"),
                    name: "skill_list".into(),
                    arguments: "{}".into(),
                }],
                ..Reply::default()
            })
        },
    )
    .unwrap();
    assert_eq!(reply.answer, "answer 3");
    assert_eq!(*seen.lock().unwrap(), vec![0, 0, 0]);
}

#[test]
fn a_no_go_tool_is_refused_before_any_dispatch() {
    let dir = temp_dir("no-go");
    let tag = Tag::new(dir.join("tag.json"));
    let assistant = Assistant {
        slug: "gardener".into(),
        display: "Gardener".into(),
        prompt: String::new(),
        clearance: Visibility::Internal,
        owner: "eva".into(),
        enabled: true,
        minted: false,
        mcps: vec!["fake".into()],
        model: String::new(),
        color: String::new(),
        icon: String::new(),
    };
    let ctx = Dispatch {
        tag: &tag,
        assistant: Some(&assistant),
        person: "eva",
        rooms: &[],
        clearance: Visibility::Internal,
    };
    let seen: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
    let counted = seen.clone();
    let mut turn = 0u8;
    queue::tool_loop(
        &|_| {},
        1,
        &[],
        vec![json!({ "role": "user", "content": "x" })],
        &ctx,
        &Registry::default(),
        |messages, _offered, _say| {
            turn += 1;
            if turn == 1 {
                Ok(Reply {
                    tool_calls: vec![ToolCall {
                        id: "n".into(),
                        name: "mcp__fake__sudo".into(),
                        arguments: "{}".into(),
                    }],
                    ..Reply::default()
                })
            } else {
                counted
                    .lock()
                    .unwrap()
                    .push(messages.last().unwrap().clone());
                Ok(Reply::default())
            }
        },
    )
    .unwrap();
    let last = seen.lock().unwrap();
    assert!(last[0]["content"]
        .as_str()
        .unwrap()
        .contains("never call sudo"));
}

#[test]
fn installed_store_services_are_tolerant_and_validate_every_string() {
    let dir = temp_dir("store");
    let path = dir.join("absent.json");
    // One test owns this env var; no other test reads it.
    std::env::set_var("LOSOS_STORE_INSTALLED_FILE", &path);
    assert_eq!(mcps::store_installed(), json!({ "items": [], "total": 0 }));

    // A raw JSON string keeps `\u0007` as a JSON escape; serde turns it
    // into a real control character for the adapter to strip.
    let hostile: Value = serde_json::from_str(
        r#"{"items":[
            {"id":"one","kind":"service","name":"Notes\u0007 here",
             "source":"catalog","publisher":"p","target":"box",
             "values":{"token":"secret-value"}},
            {"id":"two","kind":"mcp","name":"Hidden"}]}"#,
    )
    .unwrap();
    std::fs::write(&path, hostile.to_string()).unwrap();
    let answer = mcps::store_installed();
    assert_eq!(answer["total"], 1);
    let text = answer.to_string();
    assert!(
        !text.contains("secret-value"),
        "no install settings leave the adapter"
    );
    assert!(!text.contains('\u{7}'));
    assert_eq!(answer["items"][0]["name"], "Notes here");
    std::env::remove_var("LOSOS_STORE_INSTALLED_FILE");
}
