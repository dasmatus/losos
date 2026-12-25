//! How LosOS Repos's API answers.

use alloc::format;
use alloc::string::{String, ToString};
use serde_json::Value;

/// One reply, read.
#[derive(Debug, Clone, PartialEq)]
pub enum Answer {
    /// 2xx, with the body as JSON (or `Null` when it is not).
    Ok(Value),
    /// 404: no such user or repository.
    Missing,
    /// 409: the thing is there, which for "ensure" is as good as having
    /// made it.
    Exists,
    /// Anything else.
    Refused {
        /// The HTTP status.
        status: u16,
        /// LosOS Repos's own sentence, or one that names the status.
        message: String,
    },
}

impl Answer {
    /// Read a reply from its status and body.
    #[must_use]
    pub fn read(status: u16, body: &str) -> Self {
        let doc: Value = serde_json::from_str(body).unwrap_or(Value::Null);
        match status {
            200..=299 => Answer::Ok(doc),
            404 => Answer::Missing,
            409 => Answer::Exists,
            _ => Answer::Refused {
                status,
                message: doc
                    .get("message")
                    .and_then(Value::as_str)
                    .filter(|said| !said.is_empty())
                    .map_or_else(
                        || format!("LosOS Repos answered {status}"),
                        ToString::to_string,
                    ),
            },
        }
    }
}

/// The other side could not be asked: not started yet, no token yet, or the
/// request never connected. A type of its own, so a sync reports it as
/// "unavailable", the normal state of a box in its first minutes, and not as
/// a fault.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, losos_fields::Fields)]
#[fields(names(value), get, new)]
#[error("{0}")]
pub struct NotUp(String);
