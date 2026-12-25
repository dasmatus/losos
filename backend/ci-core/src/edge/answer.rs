//! What comes back: an answer's status and body, off a socket or from curl.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// An answer of the edge or of a Unix socket.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, edit(body), take(body), parts, new)]
pub struct Answer {
    code: u16,
    body: Vec<u8>,
}

impl Answer {
    /// Out of a whole HTTP/1.0 answer.
    /// # Errors
    /// When its head is cut off or has no status.
    pub fn of_http(mut raw: Vec<u8>) -> Result<Answer, String> {
        let end = raw
            .windows(4)
            .position(|bytes| bytes == b"\r\n\r\n")
            .ok_or("no end of headers")?;
        let status = Self::text(&raw[..end])?.lines().next().unwrap_or_default();
        let code = Self::number(status.split_whitespace().nth(1).ok_or("no status")?)?;
        let body = raw.split_off(end + 4);
        Ok(Answer { code, body })
    }

    fn text(raw: &[u8]) -> Result<&str, String> {
        core::str::from_utf8(raw).map_err(|err| err.to_string())
    }

    fn number(text: &str) -> Result<u16, String> {
        text.parse()
            .map_err(|err: core::num::ParseIntError| err.to_string())
    }

    #[must_use]
    pub fn is_success(&self) -> bool {
        (200..300).contains(&self.code)
    }

    /// What the log says about a refusal by the edge, `to` a path or a
    /// claim: its status and the start of its words.
    #[must_use]
    pub fn refusal(&self, to: &str) -> String {
        let words = String::from_utf8_lossy(&self.body);
        let words: String = words.chars().take(300).collect();
        format!("the edge answered {} to {to}: {words}", self.code)
    }
}

#[cfg(test)]
mod tests;
