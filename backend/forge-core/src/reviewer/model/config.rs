//! Where the box's model is and what it is sent.

use alloc::format;
use alloc::string::{String, ToString};

use losos_ai_guard::Writing;
use serde_json::{json, Value};

/// Where the model is: `LOSOS_REVIEWER_URL`, `LOSOS_REVIEWER_MODEL`,
/// `LOSOS_REVIEWER_CONTEXT`, which `modules/repos.nix` sets from
/// `losos.builder.*` when Build with AI is on. No URL, no reviewer.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, with(model), build)]
pub struct Config {
    url: String,
    model: String,
    context: u32,
    /// `curl`.
    curl: String,
    /// Reason before a written answer (`LOSOS_AI_THINKING`).
    thinking: bool,
}

/// Why there is no model to review with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unset {
    /// No address, or no model's name.
    Missing,
    /// The address, which is not on loopback: the code under review never
    /// leaves the box.
    NotLoopback(String),
}

impl Config {
    /// Read from the environment, which `value` looks a name up in.
    ///
    /// # Errors
    /// Why the reviewer has no model.
    pub fn read(value: impl Fn(&str) -> Option<String>) -> Result<Config, Unset> {
        let url = value("LOSOS_REVIEWER_URL").ok_or(Unset::Missing)?;
        let url = url.trim().trim_end_matches('/').to_string();
        if !(url.starts_with("http://127.") || url.starts_with("http://localhost")) {
            return Err(Unset::NotLoopback(url));
        }
        let model = value("LOSOS_REVIEWER_MODEL")
            .map(|m| m.trim().to_string())
            .filter(|m| !m.is_empty())
            .ok_or(Unset::Missing)?;
        let context = value("LOSOS_REVIEWER_CONTEXT")
            .and_then(|c| c.trim().parse().ok())
            .unwrap_or(12288);
        let curl = value("LOSOS_REVIEWER_CURL").unwrap_or_else(|| "curl".to_string());
        Ok(Config {
            url,
            model,
            context,
            curl,
            thinking: value("LOSOS_AI_THINKING").is_some_and(|on| on.trim() == "1"),
        })
    }

    /// The body of `POST /api/chat`, `system` as the question wrote it: each
    /// decides whether the rule on wording is in it.
    #[must_use]
    pub fn chat_body(
        &self,
        system: &str,
        user: &str,
        max_tokens: u32,
        first_tokens: bool,
    ) -> Value {
        let mut body = json!({
            "model": self.model,
            "stream": false,
            // A review comment or an issue breakdown is short; thinking first
            // only spent the answer's token budget.
            "think": false,
            "messages": [
                { "role": "system", "content": Writing::left_to(system) },
                { "role": "user", "content": user },
            ],
            "options": {
                "num_ctx": self.context,
                "num_predict": max_tokens,
                "temperature": 0,
            },
        });
        if first_tokens {
            body["logprobs"] = json!(true);
            body["top_logprobs"] = json!(5);
        }
        body
    }

    /// Whether the answer of `GET /api/tags` lists the model. A name without
    /// a tag is its `latest`.
    #[must_use]
    pub fn is_in(&self, tags: &Value) -> bool {
        let full = |name: &str| {
            if name.contains(':') {
                name.to_string()
            } else {
                format!("{name}:latest")
            }
        };
        let wanted = full(&self.model);
        tags["models"].as_array().is_some_and(|all| {
            all.iter()
                .filter_map(|m| m["name"].as_str())
                .any(|name| full(name) == wanted)
        })
    }
}
