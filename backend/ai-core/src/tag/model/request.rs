//! The streamed chat request: tools and reasoning only for a model that has
//! them, and nothing Ollama would refuse.

use losos_ai_guard::Steady;
use serde_json::{json, Value};

use super::{Capabilities, Manner};

/// One round of a turn, with the whole message list.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(build)]
pub struct ChatRequest<'a> {
    model: &'a str,
    messages: &'a [Value],
    tools: &'a [Value],
    can: Capabilities,
    manner: Manner,
}

impl ChatRequest<'_> {
    #[must_use]
    pub fn body(&self) -> Value {
        let mut body = json!({ "model": self.model, "stream": true, "messages": self.messages });
        if self.manner != Manner::Free {
            Steady::ask(&mut body);
        }
        if self.can.thinking() {
            // A short think picks better search words than none, and "low"
            // thinks about half as long as "medium" for the same calls.
            body["reasoning_effort"] = json!(if self.manner == Manner::Brief {
                "none"
            } else {
                "low"
            });
        }
        if self.can.tools() && !self.tools.is_empty() {
            body["tools"] = json!(self.tools);
            body["tool_choice"] = json!("auto");
        }
        body
    }
}

#[cfg(test)]
mod tests;
