//! The two lines of JSON at the edge's door, before it only copies bytes.

use alloc::string::{String, ToString as _};

use serde::{Deserialize, Serialize};

use crate::{Broken, Limit};

/// What the shim asks: a box for this key. Sessions of one key that are open
/// at the same time share a box, and the empty key shares with nobody.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ask {
    key: String,
}

impl Ask {
    /// Ask for a box for `key`.
    #[must_use]
    pub fn new(key: impl Into<String>) -> Self {
        Self { key: key.into() }
    }

    /// The key.
    #[must_use]
    pub fn key(&self) -> &str {
        &self.key
    }

    /// The line to send, with its end.
    #[must_use]
    pub fn line(&self) -> String {
        Line::write(self)
    }

    /// Read the line, with or without its end.
    ///
    /// # Errors
    /// It is too long or not such a line.
    pub fn read(line: &[u8]) -> Result<Self, Broken> {
        Line::read(line)
    }
}

/// What the door answers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Answer {
    /// The bytes that follow are the worker's of this box.
    Box(String),
    /// Words for a person. The door hangs up after them.
    Error(String),
}

impl Answer {
    /// The line to send, with its end.
    #[must_use]
    pub fn line(&self) -> String {
        Line::write(self)
    }

    /// Read the line, with or without its end.
    ///
    /// # Errors
    /// It is too long or not such a line.
    pub fn read(line: &[u8]) -> Result<Self, Broken> {
        Line::read(line)
    }
}

struct Line;

impl Line {
    fn write(value: &impl Serialize) -> String {
        let mut line = serde_json::to_value(value).unwrap_or_default().to_string();
        line.push('\n');
        line
    }

    fn read<'line, Value: Deserialize<'line>>(line: &'line [u8]) -> Result<Value, Broken> {
        if line.len() > Limit::Line.bytes() {
            return Err(Broken::TooLong);
        }
        serde_json::from_slice(line).map_err(|_| Broken::Unreadable)
    }
}
