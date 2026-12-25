//! Whether people can write now, and why not.

use alloc::{
    format,
    string::{String, ToString},
};

/// The gate's answer, as the pages and the API use it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gate {
    pub open: bool,
    /// `noEdge`, `secondaryPath` or `unknownTier` while closed.
    pub reason: Option<String>,
}

impl Gate {
    #[must_use]
    pub fn open() -> Gate {
        Gate {
            open: true,
            reason: None,
        }
    }
    #[must_use]
    pub fn closed(reason: &str) -> Gate {
        Gate {
            open: false,
            reason: Some(reason.to_string()),
        }
    }

    /// The message that tells a person why they cannot write now.
    #[must_use]
    pub fn closed_message(&self) -> Option<String> {
        self.reason
            .as_ref()
            .filter(|_| !self.open)
            .map(|reason| format!("forum.gate.{reason}"))
    }
}

#[test]
fn only_a_closed_gate_has_something_to_say() {
    assert_eq!(Gate::open().closed_message(), None);
    assert_eq!(
        Gate::closed("noEdge").closed_message().as_deref(),
        Some("forum.gate.noEdge")
    );
}
