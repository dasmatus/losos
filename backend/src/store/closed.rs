//! The 409s of an install: the connection gate, or an account's side.

use super::{Declined, Unavailable};

/// A 409 with a `reason`: the connection gate is closed (an agent add-on
/// needs a primary or tertiary connection, `losos_gate`), or the account a
/// service asks to run as is not open on this box now.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Closed {
    #[error("{}", .0.sentence().unwrap_or("the connection gate is closed"))]
    Gate(losos_gate::Gate),
    #[error("{}", .0.sentence())]
    Account(Unavailable),
}

impl Closed {
    #[must_use]
    pub fn reason(&self) -> Option<&'static str> {
        match self {
            Self::Gate(gate) => gate.reason().map(losos_gate::Reason::as_str),
            Self::Account(why) => Some(why.as_str()),
        }
    }

    /// Why no account was given, as the error the HTTP layer looks for.
    pub(super) fn declined(why: Declined) -> anyhow::Error {
        match why {
            Declined::Asked(invalid) => invalid.into(),
            Declined::Closed(account) => Self::Account(account).into(),
        }
    }
}
