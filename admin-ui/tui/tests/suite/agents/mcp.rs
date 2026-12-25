//! `losos mcp` against a stand-in box: the tools it lists, the calls it
//! makes, and one sign-in shared by two servers.

use std::sync::Arc;

use losos::agents::companion;
use losos::envelope::Transport;
use losos::graph::Ask;
use losos::keychain::Keychain;
use serde_json::{json, Value};

use super::{desk, ZED};
use crate::common::Client;

/// `GET /api/status` with no rebuild running.
pub(super) fn idle() -> Value {
    json!({ "state": "idle", "progress": 100, "message": "" })
}

/// The box's list of tools, as its `agentTools` field gives it.
pub(super) fn tools() -> Value {
    let tool = |name: &str, document: &str| {
        json!({ "name": name, "description": name,
            "inputSchema": { "type": "object", "properties": { "path": {} } },
            "_meta": { "losos/document": document, "losos/kind": "read" } })
    };
    json!({ "tools": [
        tool("whoami", "{ whoami { name } }"),
        tool("box_status", "{ boxStatus { state } }"),
        tool("cloud_list_folder",
            "query ($path: String) { cloudListFolder(path: $path) { entries { name } } }"),
    ] })
}

fn mcp_session(client: &Client, host: &str, calls: &[Value]) -> Vec<Value> {
    let mut lines = vec![
        json!({ "jsonrpc": "2.0", "id": 0, "method": "initialize",
            "params": { "protocolVersion": "2025-06-18", "capabilities": {},
                "clientInfo": { "name": "test", "version": "1" } } }),
        json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
    ];
    lines.extend(calls.iter().cloned());
    let input: String = lines.iter().map(|l| l.to_string() + "\n").collect();
    let r = client.run(&["mcp", "--host", host], &input);
    assert_eq!(r.code(), 0, "{}", *r.err());
    r.out()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap_or_else(|_| panic!("not JSON on stdout: {l}")))
        .collect()
}

#[test]
fn the_mcp_server_reads_the_box_as_the_companion() {
    let d = desk(&[]);
    d.write(".config/zed/settings.json", ZED);
    let r = d.client.run(&["agents", "install", "zed", "--yes"], "");
    assert_eq!(r.code(), 0, "{}", *r.err());
    let before = d.host.calls().lock().unwrap().len();
    let answers = mcp_session(
        &d.client,
        d.host.url(),
        &[
            json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" }),
            json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/call",
                "params": { "name": "whoami", "arguments": {} } }),
            json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call",
                "params": { "name": "cloud_list_folder", "arguments": { "path": "/" } } }),
        ],
    );
    assert_eq!(answers.len(), 4);
    assert_eq!(answers[0]["result"]["serverInfo"]["name"], "losos");
    assert_eq!(answers[2]["result"]["isError"], false, "{}", answers[2]);
    assert_eq!(answers[2]["result"]["structuredContent"]["name"], "matus");
    assert!(answers[3]["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains("Notes"));
    let calls = d.host.calls().lock().unwrap()[before..].to_vec();
    let paths: Vec<&str> = calls.iter().map(|c| c.1.as_str()).collect();
    assert_eq!(
        paths,
        ["/api/agents/tools", "/api/me", "/api/cloud/files?path=%2F"]
    );
    assert!(d
        .host
        .login()
        .lock()
        .unwrap()
        .shown()
        .iter()
        .all(|t| t == "authelia_at_1.sig"));

    // An hour on, the box no longer takes the access token: the server
    // refreshes once, keeps the new tokens and answers all the same.
    d.host.login().lock().unwrap().expire();
    let answers = mcp_session(
        &d.client,
        d.host.url(),
        &[json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": { "name": "box_status", "arguments": {} } })],
    );
    assert_eq!(answers[1]["result"]["isError"], false, "{}", answers[1]);
    assert_eq!(d.host.login().lock().unwrap().refreshes(), 1);
    let kept = companion::get(d.keychain.as_ref(), d.host.url())
        .unwrap()
        .unwrap();
    assert_eq!(*kept.access_token(), "authelia_at_2.sig");
    assert_eq!(*kept.refresh_token(), "authelia_rt_2.sig");

    // What the person has not let their AI tools do, the box refuses.
    let before = d.host.calls().lock().unwrap().len();
    for document in [
        "mutation { configSync { __typename } }",
        "{ peopleList { __typename } }",
    ] {
        let r = d.client.run(&["agents", "call", document], "");
        assert_eq!(r.code(), 1, "{}", *r.out());
        assert!(r.err().starts_with("403"), "{}", r.err());
    }
    assert_eq!(d.host.calls().lock().unwrap().len(), before);
}

#[test]
fn two_servers_share_one_sign_in_and_never_show_an_old_refresh_token() {
    let d = desk(&[]);
    d.write(".config/zed/settings.json", ZED);
    let r = d.client.run(&["agents", "install", "zed", "--yes"], "");
    assert_eq!(r.code(), 0, "{}", *r.err());
    // Two AI tools, each with its own `losos mcp`, one keychain.
    let lock = d.path(".local/share/losos/companion/refresh.lock");
    let keychain: Arc<dyn Keychain + Send + Sync> = d.keychain.clone();
    let link = || {
        companion::Link::new(
            keychain.clone(),
            d.host.url(),
            lock.clone(),
            losos_access::now_secs,
        )
    };
    let (a, b) = (link(), link());
    assert!(a.query(Ask::Whoami).is_ok());
    assert!(b.query(Ask::Whoami).is_ok());
    d.host.login().lock().unwrap().expire();
    // The first refreshes; the second finds the new tokens in the keychain
    // rather than showing the refresh token the first one used up, which
    // would end the sign-in for both.
    assert!(a.query(Ask::Whoami).is_ok());
    assert!(b.query(Ask::BoxStatus).is_ok());
    let login = d.host.login().lock().unwrap();
    assert_eq!(login.refreshes(), 1);
    assert_eq!(login.refresh().as_deref(), Some("authelia_rt_2.sig"));
}

#[test]
fn the_mcp_server_starts_with_no_companion_and_says_how_to_make_one() {
    let d = desk(&[]);
    let answers = mcp_session(
        &d.client,
        d.host.url(),
        &[json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": { "name": "box_status", "arguments": {} } })],
    );
    assert_eq!(answers.len(), 2);
    let result = &answers[1]["result"];
    assert_eq!(result["isError"], true);
    let text = result["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("losos agents install"), "{text}");
    assert!(d.host.calls().lock().unwrap().is_empty());
}
