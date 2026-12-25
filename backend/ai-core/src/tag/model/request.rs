//! The streamed chat request: tools and reasoning only for a model that has
//! them, and nothing Ollama would refuse.

use serde_json::{json, Value};

use super::Capabilities;

/// One round of a turn, with the whole message list.
#[derive(Debug, Clone, Copy)]
pub struct ChatRequest<'a> {
    pub model: &'a str,
    pub messages: &'a [Value],
    pub tools: &'a [Value],
    pub can: Capabilities,
}

impl ChatRequest<'_> {
    #[must_use]
    pub fn body(&self) -> Value {
        let mut body = json!({ "model": self.model, "stream": true, "messages": self.messages });
        if self.can.thinking {
            // A short think picks better search words than none, and "low"
            // thinks about half as long as "medium" for the same calls.
            body["reasoning_effort"] = json!("low");
        }
        if self.can.tools && !self.tools.is_empty() {
            body["tools"] = json!(self.tools);
            body["tool_choice"] = json!("auto");
        }
        body
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_request_carries_only_what_the_model_has() {
        let body = |able: bool| {
            ChatRequest {
                model: "m",
                messages: &[json!({ "role": "user", "content": "hi" })],
                tools: &[json!({ "type": "function" })],
                can: Capabilities {
                    tools: able,
                    thinking: able,
                },
            }
            .body()
        };
        let full = body(true);
        assert_eq!(full["tool_choice"], "auto");
        assert_eq!(full["reasoning_effort"], "low");
        let bare = body(false);
        assert!(bare.get("tools").is_none() && bare.get("reasoning_effort").is_none());
        assert!(bare.get("enable_tools").is_none() && bare.get("enable_thinking").is_none());
    }
}
