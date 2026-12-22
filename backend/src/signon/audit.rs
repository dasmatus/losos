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
    /// A right code or passkey at the second step.
    SecondStep,
    /// A wrong code or passkey at the second step, or at a passkey sign-in.
    SecondRefused,
    /// A passkey alone began a session.
    PasskeySignIn,
    /// The LosOS app opened a session with the terminal's token.
    TokenSignIn,
    /// The person added an authenticator app or a passkey.
    FactorAdded,
    /// The person removed one.
    FactorRemoved,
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
            Self::SecondStep => "second-step",
            Self::SecondRefused => "second-refused",
            Self::PasskeySignIn => "passkey-signed-in",
            Self::TokenSignIn => "token-signed-in",
            Self::FactorAdded => "factor-added",
            Self::FactorRemoved => "factor-removed",
        }
    }

    /// Write the event for `name` from `address` to the journal.
    pub fn record(self, name: &str, address: &str) {
        match self {
            Self::SignedIn
            | Self::SignedOut
            | Self::SecondStep
            | Self::PasskeySignIn
            | Self::TokenSignIn
            | Self::FactorAdded
            | Self::FactorRemoved => {
                tracing::info!(target: "audit", event = self.as_str(), name, address);
            }
            Self::Refused | Self::Banned | Self::WhileBanned | Self::SecondRefused => {
                tracing::warn!(target: "audit", event = self.as_str(), name, address);
            }
        }
    }
}
