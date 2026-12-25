use alloc::string::String;

use serde_json::{json, Value};

use super::fakes::{call, FakeBox, FakeRegistry};
use crate::server::Server;
use crate::tools::Tool;

fn answer(line: &str) -> Option<String> {
    let (lososd, registry) = (FakeBox::default(), FakeRegistry::default());
    Server::new(&lososd, &registry, "1.2.3").answer(line)
}

fn no_token() -> FakeBox {
    FakeBox::default().with_no_token(true)
}

#[test]
fn a_client_is_greeted_byte_for_byte() {
    assert_eq!(
        answer(r#"{"jsonrpc":"2.0","id":"a","method":"initialize","params":{}}"#).unwrap(),
        concat!(
            r#"{"jsonrpc":"2.0","id":"a","result":{"protocolVersion":"2024-11-05","#,
            r#""capabilities":{"tools":{}},"#,
            r#""serverInfo":{"name":"losos-mcp","version":"1.2.3"}}}"#
        )
    );
}

#[test]
fn a_broken_line_is_answered_with_its_code() {
    for (line, wanted) in [
        (
            "{",
            r#"{"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"not JSON"}}"#,
        ),
        (
            r#"{"id":7}"#,
            r#"{"jsonrpc":"2.0","id":7,"error":{"code":-32600,"message":"every call names a method"}}"#,
        ),
        (
            r#"{"id":7,"method":"resources/list"}"#,
            r#"{"jsonrpc":"2.0","id":7,"error":{"code":-32601,"message":"no such method: resources/list"}}"#,
        ),
    ] {
        assert_eq!(answer(line).unwrap(), wanted);
    }
}

#[test]
fn a_notification_and_an_empty_line_get_no_answer() {
    for line in [
        "",
        "  ",
        r#"{"method":"notifications/initialized"}"#,
        r#"{"method":"notifications/cancelled"}"#,
    ] {
        assert_eq!(answer(line), None, "{line}");
    }
}

#[test]
fn the_tools_list_is_the_servers_own_then_the_boxs() {
    let listing = json!({ "tools": [{ "name": "me" }, { "name": "cloud_file" }] });
    let me = json!({ "name": "ema", "companion": false });
    let lososd = FakeBox::answering(&[("whoami", me), ("agentTools", listing)]);
    let registry = FakeRegistry::default();
    let list = Server::new(&lososd, &registry, "1.2.3")
        .answer(r#"{"id":1,"method":"tools/list"}"#)
        .unwrap();
    let list: Value = serde_json::from_str(&list).unwrap();
    let list = list["result"]["tools"].as_array().unwrap();
    assert_eq!(list.len(), Tool::all().len() + 1);
    assert_eq!(list.last().unwrap()["name"], "cloud_file");
    // Who asks and what they may call, the box knows at once.
    let asked = lososd.asked().borrow();
    assert!(asked.iter().all(|call| call.limit().as_secs() == 10 + 15));
}

#[test]
fn the_tools_list_is_one_answer() {
    let (lososd, registry) = (no_token(), FakeRegistry::default());
    let list = Server::new(&lososd, &registry, "1.2.3").list();
    let offered = Tool::all()
        .into_iter()
        .filter(|tool| !tool.never_for_agents());
    assert_eq!(list["tools"].as_array().unwrap().len(), offered.count());
    assert_eq!(list["tools"][0]["name"], "box_status");
    assert!(list["tools"][0]["inputSchema"].is_object());
}

#[test]
fn an_empty_token_is_a_sentence_not_a_call() {
    let lososd = no_token();
    let (why, failed) = call(&lososd, "box_status", &json!({}));
    let wanted = "run losos-mcp with LOSOS_MCP_TOKEN: a token of the person the tools \
                  read as (losos_access::COMPANION or the Access tokens pane)";
    assert_eq!((why.as_str(), failed), (wanted, true));
    assert_eq!(lososd.asked().borrow().len(), 0);
}
