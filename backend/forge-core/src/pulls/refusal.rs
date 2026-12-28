//! Why a request about a pull request is refused.

use alloc::format;
use alloc::string::String;

/// The kind of refusal, which the server turns into a status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// What was asked makes no sense.
    Bad,
    /// The person may not.
    Forbidden,
    /// There is no such thing.
    Missing,
    /// It no longer fits how things stand.
    Conflict,
}

/// A refusal and the sentence the person reads.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, losos_fields::Fields)]
#[fields(get(message), copy(why), take(message))]
#[error("{message}")]
pub struct Refusal {
    why: Why,
    message: String,
}

impl Refusal {
    pub fn bad(message: impl Into<String>) -> Refusal {
        Refusal {
            why: Why::Bad,
            message: message.into(),
        }
    }

    pub fn forbidden(message: impl Into<String>) -> Refusal {
        Refusal {
            why: Why::Forbidden,
            message: message.into(),
        }
    }

    #[must_use]
    pub fn missing(what: &str) -> Refusal {
        Refusal {
            why: Why::Missing,
            message: format!("No such {what}."),
        }
    }

    pub fn conflict(message: impl Into<String>) -> Refusal {
        Refusal {
            why: Why::Conflict,
            message: message.into(),
        }
    }

    #[must_use]
    pub fn no_branch(branch: &str) -> Refusal {
        Self::bad(format!("There is no branch {branch}."))
    }

    /// The head branch was deleted.
    #[must_use]
    pub fn head_gone() -> Refusal {
        Self::bad("The branch it came from is gone.")
    }

    #[must_use]
    pub fn closed() -> Refusal {
        Self::bad("The pull request is closed.")
    }
}
