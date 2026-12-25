//! The JSON-RPC 2.0 said to an MCP server: `initialize`, the notice that it
//! is done, then one method. Both transports carry the same messages.

use alloc::format;
use alloc::string::String;

use serde_json::{json, Value};

/// The messages of one exchange, and the reading of their answers.
pub struct Rpc;

impl Rpc {
    fn request(id: u64, method: &str, params: &Value) -> Value {
        json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params })
    }

    /// The first message, in the MCP version the box's own servers speak.
    /// `version` is the box's.
    #[must_use]
    pub fn initialize(version: &str) -> Value {
        Self::request(
            1,
            "initialize",
            &json!({
                "protocolVersion": "2024-11-05",
                "capabilities": {},
                "clientInfo": { "name": "losos-tag", "version": version },
            }),
        )
    }

    /// The notice that asks for no answer.
    #[must_use]
    pub fn initialized() -> Value {
        json!({ "jsonrpc": "2.0", "method": "notifications/initialized" })
    }

    /// The one method of the exchange.
    #[must_use]
    pub fn call(method: &str, params: &Value) -> Value {
        Self::request(2, method, params)
    }

    /// Whether `answer` answers the call `message`. Notifications and
    /// another call's answer do not.
    #[must_use]
    pub fn answers(answer: &Value, message: &Value) -> bool {
        answer.get("id").is_some() && answer.get("id") == message.get("id")
    }

    /// The `result` of an answer.
    /// # Errors
    /// What the server refused the call with; `silence` when it said neither.
    pub fn result(answer: &Value, silence: &str) -> Result<Value, String> {
        if let Some(result) = answer.get("result") {
            return Ok(result.clone());
        }
        Err(answer.get("error").map_or_else(
            || silence.into(),
            |error| format!("the MCP refused the call: {error}"),
        ))
    }

    /// The last message in an HTTP answer's `text`, plain or as an event
    /// stream, whose id is that of `message`.
    #[must_use]
    pub fn matching(text: &str, message: &Value) -> Option<Value> {
        text.lines()
            .map(|line| line.strip_prefix("data:").unwrap_or(line).trim())
            .filter_map(|data| serde_json::from_str::<Value>(data).ok())
            .rfind(|value| value.get("id") == message.get("id"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_and_a_streamed_answer_are_read() {
        let call = Rpc::call("tools/list", &json!({}));
        for text in [
            r#"{"id":2,"result":{"ok":true}}"#,
            "event: message\ndata: {\"id\":1,\"result\":{}}\ndata: {\"id\":2,\"result\":{\"ok\":true}}\n",
        ] {
            let answer = Rpc::matching(text, &call).unwrap();
            assert!(Rpc::answers(&answer, &call));
            assert_eq!(Rpc::result(&answer, "?"), Ok(json!({ "ok": true })));
        }
        assert_eq!(Rpc::matching("{\"id\":1}", &call), None);
    }

    #[test]
    fn a_refusal_and_a_silence_are_told_apart() {
        let refused = json!({ "id": 2, "error": { "code": 1 } });
        assert_eq!(
            Rpc::result(&refused, "nothing"),
            Err("the MCP refused the call: {\"code\":1}".into())
        );
        assert_eq!(Rpc::result(&json!({}), "nothing"), Err("nothing".into()));
        // A notification answers no call, even one without an id.
        let notice = json!({ "method": "notifications/progress" });
        assert!(!Rpc::answers(&notice, &Rpc::initialized()));
    }
}
