//! What Ollama's answers say.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde_json::Value;
use thiserror::Error;

/// Why Ollama gave no answer.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ReplyError {
    #[error("ollama: {0}")]
    Ollama(String),
    #[error("ollama answered without a message")]
    NoMessage,
}

impl ReplyError {
    /// A request that failed: the reason in the answer, or without one what
    /// curl wrote.
    #[must_use]
    pub fn refused(doc: &Value, stderr: &str) -> ReplyError {
        let why = doc["error"].as_str().unwrap_or(stderr.trim());
        ReplyError::Ollama(why.to_string())
    }
}

/// One answer.
#[derive(Debug, Clone, Default, PartialEq, losos_fields::Fields)]
#[fields(get, take(text))]
pub struct Reply {
    text: String,
    /// The likeliest first tokens and their probabilities, when asked for.
    first: Vec<(String, f64)>,
    prompt_tokens: u64,
    answer_tokens: u64,
}

impl Reply {
    /// Read Ollama's answer.
    ///
    /// # Errors
    /// When Ollama answered with an error, or without a message.
    pub fn read(doc: &Value) -> Result<Reply, ReplyError> {
        if let Some(why) = doc["error"].as_str() {
            return Err(ReplyError::Ollama(why.to_string()));
        }
        let text = doc["message"]["content"]
            .as_str()
            .ok_or(ReplyError::NoMessage)?
            .to_string();
        let first = doc["logprobs"]
            .get(0)
            .and_then(|t| t["top_logprobs"].as_array())
            .map_or_default(|all| {
                all.iter()
                    .filter_map(|t| {
                        Some((
                            t["token"].as_str()?.to_string(),
                            libm::exp(t["logprob"].as_f64()?),
                        ))
                    })
                    .collect()
            });
        Ok(Reply {
            text,
            first,
            prompt_tokens: doc["prompt_eval_count"].as_u64().unwrap_or(0),
            answer_tokens: doc["eval_count"].as_u64().unwrap_or(0),
        })
    }
}
