//! One journal line per sign-in event, at the target `audit`, so the Logs
//! page and a problem report can find them. Never a password or a token:
//! the name, the address and what happened.

/// Something that happened at sign-in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// A right password; a session began.
    SignedIn,
    /// A wrong name or password.
    Refused,
    /// That try started a ban.
    Banned,
    /// A try while banned, not checked.
    WhileBanned,
    /// The person ended their session.
    SignedOut,
}

impl Event {
    /// The event's name in the journal.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SignedIn => "signed-in",
            Self::Refused => "refused",
            Self::Banned => "banned",
            Self::WhileBanned => "while-banned",
            Self::SignedOut => "signed-out",
        }
    }

    /// Write the event for `name` from `address` to the journal.
    pub fn record(self, name: &str, address: &str) {
        match self {
            Self::SignedIn | Self::SignedOut => {
                tracing::info!(target: "audit", event = self.as_str(), name, address);
            }
            Self::Refused | Self::Banned | Self::WhileBanned => {
                tracing::warn!(target: "audit", event = self.as_str(), name, address);
            }
        }
    }
}
