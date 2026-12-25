//! The report open on the page, and how sending it is going.

use crate::host::Host;
use alloc::format;
use alloc::string::{String, ToString};
use losos_states::State;
use serde_json::Value;

/// The report open on the page, as the box answered for it.
#[derive(losos_fields::Fields)]
#[fields(get)]
pub struct Reading {
    id: String,
    report: Option<Value>,
    sending: Value,
}

impl Reading {
    pub fn read(host: &mut dyn Host, id: &str) -> Reading {
        Reading {
            id: id.to_string(),
            report: host.get(&format!("/api/problems/{id}")),
            sending: host
                .get(&format!("/api/problems/{id}/send"))
                .unwrap_or_else(|| serde_json::json!({ "state": State::Idle })),
        }
    }

    /// Whether the box is still waiting on GitHub, so the page looks again.
    #[must_use]
    pub fn waiting(&self) -> bool {
        matches!(self.state(), State::Starting | State::SignIn)
    }

    /// How far sending the report has got.
    #[must_use]
    pub fn state(&self) -> State {
        State::read(self.sending["state"].as_str().unwrap_or("idle"))
    }
}
