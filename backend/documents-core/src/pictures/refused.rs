//! What a person's age mark does not let them choose.

/// Why a change was refused, for the page to say in its own words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Refused {
    /// `nobody` without the adult mark.
    #[error(
        "showing every picture needs an adult mark: buy with Binance once, or ask an administrator"
    )]
    NotAdult,
    /// The nudity warning off, or `nobody`, for a child.
    #[error("this account is marked as a child's, so the picture settings stay on")]
    Child,
}

impl Refused {
    /// The word the page keys its message on.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Refused::NotAdult => "adultRequired",
            Refused::Child => "childAccount",
        }
    }
}
