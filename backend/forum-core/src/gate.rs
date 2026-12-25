//! Whether people can write now, and why not.

use alloc::{
    format,
    string::{String, ToString},
};

/// The gate's answer, as the pages and the API use it.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct Gate {
    open: bool,
    /// `noEdge`, `secondaryPath` or `unknownTier` while closed.
    reason: Option<String>,
}

impl Gate {
    #[must_use]
    pub fn opened() -> Gate {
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

#[cfg(test)]
mod tests;
