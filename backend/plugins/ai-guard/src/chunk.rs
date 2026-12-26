//! One line of Ollama's streamed `/api/chat`.

use alloc::string::{String, ToString};
use serde_json::Value;

/// What one line carried.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Chunk {
    /// A piece of the answer.
    pub text: String,
    /// A piece of the reasoning before it.
    pub thinking: String,
    pub done: bool,
    pub error: Option<String>,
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
mod tests {
    use super::Chunk;

    #[test]
    fn reads_the_answer_the_reasoning_and_the_end() {
        let chunk = Chunk::parse(
            r#"{"message":{"role":"assistant","content":"","thinking":"Hm"},"done":false}"#,
        );
        assert_eq!(chunk.as_ref().map(|c| c.thinking.as_str()), Some("Hm"));
        let last = Chunk::parse(r#"{"message":{"content":"ok"},"done":true}"#).expect("a chunk");
        assert_eq!((last.text.as_str(), last.done), ("ok", true));
        assert_eq!(Chunk::parse("  "), None);
        assert!(Chunk::parse("nope").is_some_and(|c| c.error.is_some()));
    }
}
