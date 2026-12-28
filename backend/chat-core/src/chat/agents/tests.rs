use super::super::scripted::Scripted;
use super::{AgentMessage, AgentToolCall, ThinkingEdit};
use alloc::string::ToString;
use serde_json::json;

fn call(id: &str, name: &str, arguments: &str) -> AgentToolCall {
    AgentToolCall {
        id: id.into(),
        name: name.into(),
        arguments: arguments.into(),
    }
}

#[test]
fn an_agent_message_carries_completed_tool_calls() {
    let arguments = r#"{"path":"Documents/Holiday","query":"ferry"}"#;
    let content = AgentMessage {
        text: "answer",
        thinking: "looked it up",
        tool_calls: &[call("call-1", "search_cloud", arguments)],
    }
    .content();
    assert_eq!(content["body"], "answer");
    assert_eq!(content["org.losos.thinking"], "looked it up");
    assert_eq!(
        content["org.losos.tool_calls"],
        json!([{ "id": "call-1", "name": "search_cloud", "arguments": arguments }])
    );
}

#[test]
fn an_agent_edit_carries_completed_tool_calls_in_both_contents() {
    let arguments = r#"{"room":"Holiday","message":"$q"}"#;
    let content = ThinkingEdit {
        event_id: "$line",
        text: "answer",
        thinking: "looked it up",
        tool_calls: &[call("call-2", "read_room", arguments)],
    }
    .content();
    let expected = json!([{ "id": "call-2", "name": "read_room", "arguments": arguments }]);
    assert_eq!(content["org.losos.tool_calls"], expected);
    assert_eq!(content["m.new_content"]["org.losos.tool_calls"], expected);
    assert_eq!(content["org.losos.thinking"], "looked it up");
    assert_eq!(content["body"], "* answer");
    assert_eq!(content["m.new_content"]["body"], "answer");
}

#[test]
fn no_tool_calls_leave_the_field_off_the_wire() {
    let content = AgentMessage {
        text: "answer",
        thinking: "",
        tool_calls: &[],
    }
    .content();
    assert!(content.get("org.losos.tool_calls").is_none());
    assert!(content.get("org.losos.thinking").is_none());
}

#[test]
fn an_edit_replaces_the_message_it_names() {
    let content = ThinkingEdit {
        event_id: "$line",
        text: "hello",
        thinking: " ",
        tool_calls: &[],
    }
    .content();
    assert_eq!(
        content.to_string(),
        r#"{"msgtype":"m.notice","body":"* hello","m.new_content":{"msgtype":"m.notice","body":"hello"},"m.relates_to":{"rel_type":"m.replace","event_id":"$line"}}"#
    );
}

#[test]
fn a_notice_carries_html_only_when_there_is_some() {
    let with = AgentMessage::plain("hello", Some("<b>hello</b>"));
    assert_eq!(with["format"], "org.matrix.custom.html");
    assert_eq!(with["formatted_body"], "<b>hello</b>");
    let without = AgentMessage::plain("hello", Some("  "));
    assert_eq!(without, json!({ "msgtype": "m.notice", "body": "hello" }));
}

#[test]
fn typing_is_the_agent_s_own() {
    let hs = Scripted::always(json!({}));
    hs.service().typing("!r:b", "@bot:b", true).unwrap();
    let sent = hs.last();
    assert_eq!(*sent.body(), json!({ "typing": true, "timeout": 30_000 }));
    assert_eq!(
        *sent.path(),
        "/_matrix/client/v3/rooms/%21r%3Ab/typing/%40bot%3Ab?user_id=%40bot%3Ab"
    );
}
