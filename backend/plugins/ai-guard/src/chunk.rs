//! One line of Ollama's streamed `/api/chat`.

use alloc::string::{String, ToString};
use serde_json::Value;

/// What one line carried.
#[derive(Debug, Clone, PartialEq, Eq, Default, losos_fields::Fields)]
#[fields(get, with(text, thinking, done))]
pub struct Chunk {
    /// A piece of the answer.
    text: String,
    /// A piece of the reasoning before it.
    thinking: String,
    done: bool,
    error: Option<String>,
}

impl Chunk {
    /// `None` for a blank line; a line that is not JSON reads as an error.
    #[must_use]
    pub fn parse(line: &str) -> Option<Chunk> {
        let line = line.trim();
        if line.is_empty() {
            return None;
        }
        let Ok(doc) = serde_json::from_str::<Value>(line) else {
            return Some(Chunk {
                error: Some("the model's answer was not JSON".into()),
                ..Chunk::default()
            });
        };
        Some(Chunk {
            text: doc["message"]["content"].as_str().unwrap_or("").to_string(),
            thinking: doc["message"]["thinking"]
                .as_str()
                .unwrap_or("")
                .to_string(),
            done: doc["done"].as_bool() == Some(true),
            error: doc["error"].as_str().map(str::to_string),
        })
    }
}

#[cfg(test)]
mod tests;
