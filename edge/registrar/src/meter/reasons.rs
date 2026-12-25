//! Why a meter ended or refused, in words.

use super::{EndReason, Refusal};

impl EndReason {
    #[must_use]
    pub const fn message(self) -> &'static str {
        match self {
            Self::Buyer => "You stopped it.",
            Self::GroupLeft => {
                "A box that ran this model left its group. Start the model again to use another group."
            }
            Self::TapClosed => "The wallet closed one of its taps.",
            Self::GroupFailed => {
                "The boxes picked for this model could not run it. Start it again to use other boxes."
            }
        }
    }
}

impl Refusal {
    #[must_use]
    pub const fn message(self) -> &'static str {
        match self {
            Self::Balance => {
                "the balance cannot cover this request; top it up, or ask for fewer tokens"
            }
            Self::Rate => {
                "this model has used what you allowed per hour; wait a little, or allow more"
            }
            Self::Closed => "this model is not running for you; start it again",
        }
    }
}
