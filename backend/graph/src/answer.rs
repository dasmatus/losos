//! What a route answered, and the GraphQL error a refusal becomes.

use async_graphql::{Error, ErrorExtensions, Value as GraphValue};
use serde_json::Value;

/// A route's answer: its HTTP status and its JSON body.
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(get, new)]
pub struct Answer {
    status: u16,
    body: Value,
}

impl Answer {
    /// The body of an answer that went well, or the error it is.
    pub(crate) fn into_body(self) -> Result<Value, Error> {
        if (200..300).contains(&self.status) {
            return Ok(self.body);
        }
        Err(self.error())
    }

    /// Whether a plain text refusal is a line to show, not a page.
    fn sentence(text: &str) -> bool {
        text.len() <= 1000 && !text.trim_start().starts_with('<')
    }

    /// The refusal as an error: the route's own sentence as the message,
    /// the status and whatever else the body says as its extensions.
    fn error(self) -> Error {
        let mut details = match self.body {
            Value::Object(details) => details,
            // An extractor refuses in plain text: which value, and why.
            Value::String(text) if Self::sentence(&text) => {
                serde_json::Map::from_iter([("error".to_string(), Value::String(text))])
            }
            _ => serde_json::Map::new(),
        };
        let message = match details.remove("error") {
            Some(Value::String(sentence)) if !sentence.is_empty() => sentence,
            _ => format!("HTTP {}", self.status),
        };
        let status = self.status;
        Error::new(message).extend_with(|_, extensions| {
            for (key, value) in details {
                extensions.set(key, GraphValue::from_json(value).unwrap_or_default());
            }
            extensions.set("status", status);
        })
    }
}
