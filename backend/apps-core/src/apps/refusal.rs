//! What a request about an app can be turned down with, in a sentence.

use alloc::{format, string::String};

/// A request the owner can act on, in a sentence. The HTTP layer answers it
/// as a 400.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct Invalid(pub String);

/// An install that cannot happen on this box right now: apps off, a name
/// already in use, a job already running. The HTTP layer answers it as a 409.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct Conflict(pub String);

impl Conflict {
    /// A job for `release` still runs.
    #[must_use]
    pub fn still_changing(release: &str) -> Self {
        Self(format!(
            "{release} is still being changed. Wait for it to finish."
        ))
    }
}

/// An app this box will not run, and why, in a sentence for the owner.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct Refusal(pub String);

impl Refusal {
    /// The refusal as the answer of whatever was being checked.
    ///
    /// # Errors
    /// Always: `why` is the error.
    pub fn because<Answer>(why: impl Into<String>) -> Result<Answer, Self> {
        Err(Self(why.into()))
    }
}
