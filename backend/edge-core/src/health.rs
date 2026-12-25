//! An edge's `GET /health` answer.

use alloc::string::{String, ToString};
use serde_json::Value;

/// The body of `GET /health`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Health;

impl Health {
    /// The version the body named, when it was JSON. The registrar usually
    /// answers the word `ok`; then this is `None`.
    #[must_use]
    pub fn version(body: &str) -> Option<String> {
        let answer: Value = serde_json::from_str(body.trim()).ok()?;
        answer
            .get("version")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|version| !version.is_empty() && version.len() <= 64)
            .map(str::to_string)
    }
}
