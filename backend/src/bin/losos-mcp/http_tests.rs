//! Tests of the calls this server makes, against a stand-in box.

use losos_ctl::agents::GrantFile;
use losos_ctl::graph_text::GraphText;
use losos_mcp_core::server::Server;
use serde_json::{json, Value};

use crate::curl::Curl;
use crate::fake_box::FakeBox;
use crate::tag_registry::TagRegistry;
use crate::Lines;

/// The listing `agentTools` gives of the tools called `names`.
fn listed(names: &[&str]) -> (u16, Value) {
    let catalogue = GraphText::catalogue();
    let tools: Vec<_> = names
        .iter()
        .map(|name| catalogue.named(name).unwrap().listing())
        .collect();
    FakeBox::field("agentTools", &json!({ "tools": tools }))
}

/// The result of one `tools/call` as an MCP client sees it.
fn call(lososd: &Curl, name: &str, args: &Value) -> Value {
    result(
        lososd,
        "tools/call",
        &json!({ "name": name, "arguments": args }),
    )
}

/// The result of one line on the server's standard input.
fn result(lososd: &Curl, method: &str, params: &Value) -> Value {
    let line = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
    let files = TagRegistry::new(GrantFile::from_env());
    let mut out = Vec::new();
    let server = Server::new(lososd, &files, "1.2.3");
    Lines(server).serve(line.to_string().as_bytes(), &mut out);
    let mut reply: Value = serde_json::from_slice(&out).unwrap();
    reply["result"].take()
}

/// The text of a call's result.
fn text(result: &Value) -> &str {
    result["content"][0]["text"].as_str().unwrap()
}

/// The envelope a call's result carries.
fn envelope(result: &Value) -> Value {
    serde_json::from_str(text(result)).unwrap()
}

/// The names `tools/list` gives when the box says the token is `me`.
fn offered(me: &Value) -> Vec<String> {
    let answers = vec![
        Some(FakeBox::field("whoami", me)),
        Some(listed(&["tag_area", "tag_ask_stop"])),
    ];
    let list = result(FakeBox::start(answers).lososd(), "tools/list", &json!({}));
    let tools = list["tools"].as_array().unwrap();
    let names = tools.iter().map(|tool| tool["name"].as_str().unwrap());
    names.map(str::to_string).collect()
}

#[test]
fn a_read_asks_the_field_as_the_tokens_person() {
    let fake = FakeBox::start(vec![Some(FakeBox::field("search", &json!({ "hits": [] })))]);
    let result = call(fake.lososd(), "cloud_search", &json!({ "q": "tax" }));
    assert_eq!(result["isError"], false);
    let envelope = envelope(&result);
    assert_eq!(envelope["answer"], json!({ "hits": [] }));
    assert_eq!(envelope["validation"]["status"], "read");
    let asked = fake.asked();
    let head = asked[0].head();
    assert!(head.starts_with("POST /api/graphql "), "{head}");
    assert!(
        head.contains("Authorization: Bearer ada-token\r\n"),
        "{head}"
    );
    assert!(!head.contains("X-Losos-Confirm"), "{head}");
    assert_eq!(asked[0].body()["variables"], json!({ "q": "tax" }));
}

#[test]
fn a_destructive_call_carries_its_confirmation() {
    let done = FakeBox::field("tagAskStop", &json!({ "ok": true }));
    let fake = FakeBox::start(vec![Some(listed(&["tag_ask_stop"])), Some(done)]);
    let args = json!({ "id": "a1", "confirm": "tag_ask_stop" });
    let result = call(fake.lososd(), "tag_ask_stop", &args);
    assert_eq!(result["isError"], false, "{result}");
    assert_eq!(envelope(&result)["validation"]["status"], "written");
    let asked = fake.asked();
    let head = asked[1].head();
    assert!(head.contains("X-Losos-Confirm: tag_ask_stop\r\n"), "{head}");
    assert_eq!(asked[1].body()["variables"], json!({ "id": "a1" }));
    let query = asked[1].body()["query"].as_str().unwrap();
    assert!(query.contains("tagAskStop"), "{query}");
}

#[test]
fn a_refusal_is_an_error_with_the_boxs_words() {
    let refusal = json!({ "data": null, "errors": [{
        "message": "not yours", "path": ["tagAskStop"], "extensions": { "status": 403 },
    }] });
    let fake = FakeBox::start(vec![
        Some(listed(&["tag_ask_stop"])),
        Some((200, refusal.clone())),
    ]);
    let args = json!({ "id": "a1", "confirm": "tag_ask_stop" });
    let result = call(fake.lososd(), "tag_ask_stop", &args);
    assert_eq!(result["isError"], true);
    let validation = envelope(&result)["validation"].take();
    assert_eq!(validation["status"], "failed");
    assert_eq!(validation["error"], "not yours");
    assert_eq!(validation["code"], 403);
    assert!(validation.get("document").is_none(), "{validation}");

    let fake = FakeBox::start(vec![Some((200, refusal))]);
    let result = call(fake.lososd(), "me", &json!({}));
    assert_eq!(result["isError"], true);
    assert_eq!(envelope(&result)["validation"]["error"], "not yours");
}

#[test]
fn an_expired_token_is_named_and_not_a_missing_tool() {
    let expired = Some((401, json!({ "error": "sign in again" })));
    let result = call(
        FakeBox::start(vec![expired]).lososd(),
        "mail_send",
        &json!({}),
    );
    assert_eq!(result["isError"], true);
    assert_eq!(text(&result), "sign in again");
}

#[test]
fn a_write_cut_off_says_to_check_first() {
    let fake = FakeBox::start(vec![None, None]);
    let asked = json!({ "question": "why?" });
    let result = call(fake.lososd(), "tag_ask", &asked);
    assert_eq!(result["isError"], true);
    let error = envelope(&result)["validation"]["error"].to_string();
    assert!(error.contains("check before trying again"), "{error}");
    let read = envelope(&call(fake.lososd(), "tag_view", &json!({})));
    let error = read["validation"]["error"].to_string();
    assert!(error.contains("did not answer"), "{error}");
    assert!(!error.contains("unknown"), "{error}");
}

#[test]
fn the_clearance_is_offered_to_the_person_alone() {
    let clearance = "tag_clearance".to_string();
    let own = offered(&json!({ "name": "ada", "companion": false }));
    let agent = offered(&json!({ "name": "ada", "companion": true }));
    let spare = offered(&json!({ "name": null, "spareKey": true, "companion": null }));
    assert!(own.contains(&clearance) && spare.contains(&clearance));
    assert!(!agent.contains(&clearance));
    // The box's own two serve every token it lists them for.
    for names in [own, agent, spare] {
        let count = |name: &str| names.iter().filter(|own| *own == name).count();
        assert_eq!((count("tag_area"), count("tag_ask_stop")), (1, 1));
    }
}

#[test]
fn a_box_that_does_not_say_who_asks_is_not_asked_again() {
    let fake = FakeBox::start(vec![None, Some(listed(&["tag_ask_stop"]))]);
    let list = result(fake.lososd(), "tools/list", &json!({}));
    let has = |name: &str| {
        let mut tools = list["tools"].as_array().unwrap().iter();
        tools.any(|tool| tool["name"] == name)
    };
    assert!(has("cloud_search"));
    assert!(!has("tag_ask_stop"));
}
