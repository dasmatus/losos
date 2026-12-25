//! What the cloud asks the fetcher, and what comes back: one JSON line in,
//! one JSON line and the feed's body out.

use super::Limit;
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// What the cloud asks the fetcher.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, with, build)]
#[serde(default, rename_all = "camelCase")]
pub struct Request {
    url: String,
    /// From the last read, so an unchanged feed answers 304.
    etag: String,
    last_modified: String,
}

/// What came back.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, build)]
#[serde(default, rename_all = "camelCase")]
pub struct Answer {
    /// The HTTP status of the last response; 0 when there was none.
    status: u16,
    etag: String,
    last_modified: String,
    /// Why there was no response, in words.
    error: String,
    #[serde(skip)]
    body: Vec<u8>,
}

impl Request {
    /// The longest request line the fetcher reads.
    #[must_use]
    pub const fn longest_line() -> usize {
        Limit::Url.value() * 2 + 4096
    }

    /// The request in a line, if it is one.
    #[must_use]
    pub fn read(line: &str) -> Option<Request> {
        serde_json::from_str(line.trim()).ok()
    }

    /// The request as the line the fetcher reads.
    #[must_use]
    pub fn line(&self) -> String {
        let mut line = serde_json::to_string(self).unwrap_or_default();
        line.push('\n');
        line
    }
}

impl Answer {
    /// The most bytes an answer has: its line and the largest feed.
    #[must_use]
    pub const fn longest() -> usize {
        Limit::Bytes.value() + 64 * 1024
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
        let end = raw
            .iter()
            .position(|byte| *byte == b'\n')
            .unwrap_or(raw.len());
        let mut answer: Answer = serde_json::from_slice(&raw[..end]).ok()?;
        answer.body = raw.get(end + 1..).unwrap_or_default().to_vec();
        Some(answer)
    }
}

#[cfg(test)]
mod tests;
