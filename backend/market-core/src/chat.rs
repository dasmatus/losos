//! One request to a model that runs on lent memory.

use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{json, Value};

use crate::{Amount, Name, Size};

/// A buyer's request to a model, as it leaves the box. The edge checks it
/// again against the model's context length (`inference::chat_ask`
/// there); these are its limits that do not depend on the model.
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(get, set(max_tokens, temperature, top_p, stop), build)]
pub struct ChatAsk {
    meter: String,
    /// `(role, content)`.
    messages: Vec<(String, String)>,
    max_tokens: Option<u64>,
    temperature: Option<f64>,
    top_p: Option<f64>,
    stop: Vec<String>,
}

impl ChatAsk {
    pub(crate) fn validate(&self) -> Result<(), &'static str> {
        let unit =
            |v: Option<f64>, hi: f64| v.is_none_or(|x| x.is_finite() && (0.0..=hi).contains(&x));
        if !Name::is_meter(&self.meter) {
            Err("meter is not valid")
        } else if self.messages.is_empty() || self.messages.len() > Size::ChatMessages.value() {
            Err("send one to 256 messages")
        } else if self
            .messages
            .iter()
            .any(|(role, _)| !matches!(role.as_str(), "system" | "user" | "assistant"))
        {
            Err("a message's role is system, user or assistant")
        } else if self.messages.iter().map(|(_, c)| c.len()).sum::<usize>()
            > Size::PromptBytes.value()
        {
            Err("the messages are too long")
        } else if self
            .max_tokens
            .is_some_and(|n| n == 0 || n > Amount::AnswerTokens.value())
        {
            Err("maxTokens is from one to the model's context length")
        } else if !unit(self.temperature, 2.0) || !unit(self.top_p, 1.0) {
            Err("a sampling setting is out of range")
        } else if self.stop.len() > Size::StopStrings.value()
            || self
                .stop
                .iter()
                .any(|s| s.is_empty() || s.len() > Size::StopString.value())
        {
            Err("at most four stop strings, each short")
        } else {
            Ok(())
        }
    }

    pub(crate) fn body(&self) -> Value {
        let mut doc = json!({
            "meter": self.meter,
            "messages": self
                .messages
                .iter()
                .map(|(role, content)| json!({ "role": role, "content": content }))
                .collect::<Vec<_>>(),
        });
        if let Some(n) = self.max_tokens {
            doc["maxTokens"] = json!(n);
        }
        if let Some(t) = self.temperature {
            doc["temperature"] = json!(t);
        }
        if let Some(p) = self.top_p {
            doc["topP"] = json!(p);
        }
        if !self.stop.is_empty() {
            doc["stop"] = json!(self.stop);
        }
        doc
    }
}
