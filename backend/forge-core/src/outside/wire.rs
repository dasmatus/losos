//! What the server asks the fetcher, and what comes back: one JSON line
//! in, one JSON line and the bytes out.

use super::Linked;
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// How much one question may take.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limit {
    Seconds,
    Bytes,
}

impl Limit {
    #[must_use]
    pub const fn value(self) -> usize {
        match self {
            Limit::Seconds => 20,
            Limit::Bytes => 10 * 1024 * 1024,
        }
    }
}

/// What the server asks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "ask", rename_all = "kebab-case")]
pub enum Ask {
    /// The picture at an address.
    Picture { url: String },
}

impl Ask {
    /// The longest line the fetcher reads.
    #[must_use]
    pub const fn longest_line() -> usize {
        Linked::longest() * 2 + 4096
    }

    /// The question in a line, if it is one.
    #[must_use]
    pub fn read(line: &str) -> Option<Ask> {
        serde_json::from_str(line.trim()).ok()
    }

    /// The question as the line the fetcher reads.
    #[must_use]
    pub fn line(&self) -> String {
        let mut line = serde_json::to_string(self).unwrap_or_default();
        line.push('\n');
        line
    }
}

/// What came back.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get)]
#[serde(default)]
pub struct Answer {
    /// The HTTP status of the last response; 0 when there was none.
    status: u16,
    /// Why there was no response, for the log.
    error: String,
    #[serde(skip)]
    body: Vec<u8>,
}

impl Answer {
    /// The most bytes an answer has: its line and the largest body.
    #[must_use]
    pub const fn longest() -> usize {
        Limit::Bytes.value() + 64 * 1024
    }

    /// What a site said.
    #[must_use]
    pub fn of(status: u16, body: Vec<u8>) -> Answer {
        Answer {
            status,
            error: String::new(),
            body,
        }
    }

    /// No answer, and why.
    #[must_use]
    pub fn failed(error: String) -> Answer {
        Answer {
            error,
            ..Answer::default()
        }
    }

    /// The answer's line, without its end; the body goes after it.
    #[must_use]
    pub fn head(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{}".into())
    }

    /// The answer in what the fetcher wrote; `None` when its line is not
    /// JSON.
    #[must_use]
    pub fn read(raw: &[u8]) -> Option<Answer> {
        let end = raw.iter().position(|byte| *byte == b'\n')?;
        let mut answer: Answer = serde_json::from_slice(&raw[..end]).ok()?;
        answer.body = raw[end + 1..].to_vec();
        Some(answer)
    }
}

#[cfg(test)]
mod tests;
