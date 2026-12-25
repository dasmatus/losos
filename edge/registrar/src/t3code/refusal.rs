//! Why a session starts on no box, in words for a person.

use losos_t3_core::Answer;

/// What the shim is told instead of a box.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Refusal {
    Unclear,
    Full,
    NoneConnected,
    NoneAnswered,
}

impl Refusal {
    pub(crate) fn answer(self) -> Answer {
        Answer::Error(self.words().to_string())
    }

    fn words(self) -> &'static str {
        match self {
            Self::Unclear => "The edge did not understand the request to start an agent.",
            Self::Full => "Too many agents are running. Close one and try again.",
            Self::NoneConnected => {
                "None of the boxes that run agents is connected to this edge. Turn one on and try again."
            }
            Self::NoneAnswered => {
                "No box answered. Check that T3 Code is on and set to work for the edge on at least one box, then try again."
            }
        }
    }
}
