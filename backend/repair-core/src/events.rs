//! What OpenCode printed, one JSON event a line.

use alloc::string::{String, ToString};

use losos_ai_core::tag::NoGo;
use serde_json::Value;

/// How one ask of one model ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Heard {
    /// It answered with this text.
    Text(String),
    /// Its limit is reached. The unix time it may be asked again, when it
    /// named one.
    Limited(Option<u64>),
    /// It used a tool it may not use, so nothing it wrote counts.
    Forbidden(String),
    /// No answer.
    Silent,
}

/// The events of one ask.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(names(output), new)]
pub struct Events<'a>(&'a str);

impl Events<'_> {
    #[must_use]
    pub fn heard(self) -> Heard {
        let mut text = None;
        let events = self
            .0
            .lines()
            .filter_map(|line| serde_json::from_str::<Value>(line).ok());
        for event in events {
            match event["type"].as_str() {
                Some("limit") => return Self::limited(&event),
                Some("tool_use") => {
                    if let Some(tool) = Self::forbidden(&event["part"]) {
                        return Heard::Forbidden(tool);
                    }
                }
                Some("text") => text = event["part"]["text"].as_str().map(ToString::to_string),
                _ => {}
            }
        }
        text.filter(|text| !text.trim().is_empty())
            .map_or(Heard::Silent, Heard::Text)
    }

    /// A refusal that asks for patience. One about load, not about use, is
    /// the same as no answer.
    fn limited(event: &Value) -> Heard {
        let message = event["message"]
            .as_str()
            .unwrap_or_default()
            .to_ascii_lowercase();
        let is_limit = ["usage", "limit", "quota", "too many"]
            .iter()
            .any(|word| message.contains(word));
        if !is_limit {
            return Heard::Silent;
        }
        Heard::Limited(event["next"].as_u64().map(|millis| millis.div_ceil(1000)))
    }

    /// Only the two ways to read the web are allowed. `LosOS` Tag's no-gos
    /// are asked too, so a rule added there holds here.
    fn forbidden(part: &Value) -> Option<String> {
        let tool = part["tool"].as_str().unwrap_or("unknown");
        let input = &part["state"]["input"];
        let asked = if tool == "invalid" {
            input["tool"].as_str().unwrap_or(tool)
        } else {
            tool
        };
        let path = input["path"]
            .as_str()
            .or_else(|| input["filePath"].as_str());
        let is_web = matches!(asked, "webfetch" | "websearch" | "invalid");
        (!is_web || NoGo::covering(asked, path).is_some()).then(|| asked.to_string())
    }
}
