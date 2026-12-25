//! The report open on the page, and how sending it is going.

use crate::host::Host;
use alloc::format;
use alloc::string::{String, ToString};
use serde_json::Value;

/// The report open on the page, as the box answered for it.
pub struct Reading {
    pub id: String,
    pub report: Option<Value>,
    pub sending: Value,
}

impl Reading {
    pub fn read(host: &mut dyn Host, id: &str) -> Reading {
        Reading {
            id: id.to_string(),
            report: host.get(&format!("/api/problems/{id}")),
            sending: host
                .get(&format!("/api/problems/{id}/send"))
                .unwrap_or_else(|| serde_json::json!({ "state": "idle" })),
        }
    }

    /// Whether the box is still waiting on GitHub, so the page looks again.
    #[must_use]
    pub fn waiting(&self) -> bool {
        matches!(self.sending["state"].as_str(), Some("starting" | "sign-in"))
    }
}
