//! Why somebody cannot be asked for a review.

use super::Refusal;
use alloc::string::ToString;

/// The reasons, in the words the person reads.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ReviewerRefusal<'a> {
    #[error("There is no account {0}.")]
    Unknown(&'a str),
    #[error("The author cannot review their own pull request.")]
    Author,
    #[error("{0} cannot see this repository.")]
    CannotSee(&'a str),
    #[error("LosOS Reviewer is experimental and off. Turn it on under Settings → AI.")]
    Experimental,
    #[error("LosOS Reviewer needs the box's code model (the one Build with AI runs). Turn the master AI switch off under Settings → AI, then turn on LosOS Reviewer.")]
    NoModel,
    #[error("AI review is off for this repository. Turn it on in its settings.")]
    OffHere,
}

impl From<ReviewerRefusal<'_>> for Refusal {
    fn from(refusal: ReviewerRefusal<'_>) -> Refusal {
        Refusal::bad(refusal.to_string())
    }
}
