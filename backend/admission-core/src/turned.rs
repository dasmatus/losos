//! The answers to a caller turned away before their sections are looked at.

use losos_wire_core::answer::Answer;
use serde_json::{json, Value};

/// Why.
#[derive(Debug, Clone, PartialEq)]
pub enum Turned {
    /// Too many wrong tries: wait this many seconds.
    Throttled(u64),
    /// Signed in, but a moderator suspended the account.
    Suspended(Value),
    /// Signed in, but the people file does not list them any more.
    NoAccount,
    /// Nobody this box knows.
    Unknown,
    /// The market, while schizo mode is on.
    Schizo {
        /// Whether the call only reads.
        reads: bool,
    },
}

impl Turned {
    /// The audit log's word for it.
    #[must_use]
    pub fn outcome(&self) -> &'static str {
        match self {
            Self::Throttled(_) => "throttled",
            Self::Suspended(_) | Self::NoAccount => "no account",
            Self::Unknown => "unauthorized",
            Self::Schizo { .. } => "schizo",
        }
    }

    /// The answer.
    // Someone without an account gets a 403: a 401 would send the page back
    // to LosOS Login, which would send it straight back here. A read of the
    // market is its own "not offered here", which every pane already shows.
    #[must_use]
    pub fn answer(self) -> Answer {
        match self {
            Self::Throttled(secs) => {
                Answer::said(429, "too many failed attempts; slow down").after(secs)
            }
            Self::Suspended(hold) => Answer::said(403, "a moderator has suspended your account")
                .with("noAccount", true)
                .with("suspended", hold),
            Self::NoAccount => Answer::said(403, "your account is not on this box any more")
                .with("noAccount", true),
            Self::Unknown => Answer::said(401, "unauthorized"),
            Self::Schizo { reads: true } => {
                Answer::new(200, json!({ "available": false, "schizo": true }))
            }
            Self::Schizo { reads: false } => Answer::said(
                403,
                "schizo mode is on: nothing is bought or sold with this box",
            )
            .with("schizo", true),
        }
    }
}
