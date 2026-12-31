//! The mesh's head, the fallback a turn asks when the box cannot answer: an
//! OpenAI-compatible endpoint the edge runs for a model group, never a
//! hosted service. Here are the question it is sent and its answer read.

use alloc::format;
use alloc::string::{String, ToString};

use serde_json::{json, Value};

use super::Limit;
use crate::writing::Writing;

/// The mesh's head for one model.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(new)]
pub struct MeshHead<'a> {
    /// The endpoint, without the `/chat/completions` path.
    url: &'a str,
    /// The model the head serves.
    model: &'a str,
}

impl MeshHead<'_> {
    /// The most bytes of an answer: it comes from another machine, and one
    /// turn's text with its reasoning is far below this.
    #[must_use]
    pub fn most_bytes() -> usize {
        4 * 1024 * 1024
    }

    #[must_use]
    pub fn address(&self) -> String {
        format!("{}/chat/completions", self.url.trim_end_matches('/'))
    }

    /// One non-streaming turn.
    #[must_use]
    pub fn question(&self, prompt: &str) -> Value {
        json!({
            "model": self.model,
            "stream": false,
            "messages": [
                { "role": "system", "content": Writing::with("You are LosOS Tag. Answer from the material alone.") },
                { "role": "user", "content": prompt },
            ],
        })
    }

    /// The text of the head's answer, cut to a turn's length.
    /// # Errors
    /// When it is not an answer.
    pub fn read(answer: &[u8]) -> Result<String, String> {
        let answer: Value = serde_json::from_slice(answer)
            .map_err(|e| format!("the mesh answer was not JSON: {e}"))?;
        answer["choices"][0]["message"]["content"]
            .as_str()
            .map(|text| text.chars().take(Limit::AnswerChars.count()).collect())
            .ok_or_else(|| "the mesh head answered nothing".to_string())
    }
}

#[cfg(test)]
mod tests;
