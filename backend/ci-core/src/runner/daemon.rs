//! What the runner makes of its daemon's answers.

use alloc::format;
use alloc::string::{String, ToString};
use serde_json::Value;

/// An answer on the runner socket.
pub struct Daemon;

impl Daemon {
    /// What the runner says about a status it did not expect.
    #[must_use]
    pub fn refusal(code: u16, body: &[u8]) -> String {
        format!(
            "the daemon answered {code}: {}",
            String::from_utf8_lossy(body)
        )
    }

    /// Why it refused, in the words of its `error`, else of the whole body.
    #[must_use]
    pub fn reason(body: &[u8]) -> String {
        let answer: Value = serde_json::from_slice(body).unwrap_or_default();
        answer["error"].as_str().map_or_else(
            || String::from_utf8_lossy(body).into_owned(),
            ToString::to_string,
        )
    }

    /// Whether the answer to a report says that the run was cancelled.
    /// # Errors
    /// When the answer is not JSON.
    pub fn stops(body: &[u8]) -> Result<bool, serde_json::Error> {
        let answer: Value = serde_json::from_slice(body)?;
        Ok(answer["stop"].as_bool().unwrap_or(false))
    }
}

#[cfg(test)]
mod tests;
