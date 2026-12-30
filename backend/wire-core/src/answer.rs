//! An answer of the web API before the web server writes it.

use alloc::string::{String, ToString};

use serde_json::{json, Value};

/// A status, a JSON body and how long the caller should wait.
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(get, take(body))]
pub struct Answer {
    status: u16,
    body: Value,
    /// Seconds for `Retry-After`.
    retry_after: Option<u64>,
}

impl Answer {
    /// `body` under `status`.
    #[must_use]
    pub fn new(status: u16, body: Value) -> Self {
        Self {
            status,
            body,
            retry_after: None,
        }
    }

    /// `{"error": why}` under `status`.
    #[must_use]
    pub fn said(status: u16, why: impl Into<String>) -> Self {
        Self::new(status, json!({ "error": why.into() }))
    }

    /// The same with `value` as `key`, which a page looks for.
    #[must_use]
    pub fn with(mut self, key: &str, value: impl Into<Value>) -> Self {
        if let Value::Object(fields) = &mut self.body {
            fields.insert(key.to_string(), value.into());
        }
        self
    }

    /// The same, asking the caller to wait `secs` seconds.
    #[must_use]
    pub fn after(mut self, secs: u64) -> Self {
        self.retry_after = Some(secs);
        self
    }
}
