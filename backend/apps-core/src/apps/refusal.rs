//! What a request about an app can be turned down with, in a sentence.

use alloc::{format, string::String};

/// A request the owner can act on, in a sentence. The HTTP layer answers it
/// as a 400.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, losos_fields::Fields)]
#[fields(names(reason), get, new)]
#[error("{0}")]
pub struct Invalid(String);

/// An install that cannot happen on this box right now: apps off, a name
/// already in use, a job already running. The HTTP layer answers it as a 409.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, losos_fields::Fields)]
#[fields(names(value), new)]
#[error("{0}")]
pub struct Conflict(String);

impl Conflict {
    /// The box was built without apps.
    #[must_use]
    pub fn none_here() -> Self {
        Self("This box runs no apps of its own.".into())
    }

    /// Somebody else saved while this one was being written.
    #[must_use]
    pub fn changed_meanwhile() -> Self {
        Self(
            "This Compose file was changed on the box since you opened it. \
             Open it again to see that change, then make yours."
                .into(),
        )
    }

    /// A job for `release` still runs.
    #[must_use]
    pub fn still_changing(release: &str) -> Self {
        Self(format!(
            "{release} is still being changed. Wait for it to finish."
        ))
    }
}

/// An app this box will not run, and why, in a sentence for the owner.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, losos_fields::Fields)]
#[fields(names(value), get, take, new)]
#[error("{0}")]
pub struct Refusal(String);

impl Refusal {
    /// The refusal as the answer of whatever was being checked.
    ///
    /// # Errors
    /// Always: `why` is the error.
    pub fn because<Answer>(why: impl Into<String>) -> Result<Answer, Self> {
        Err(Self(why.into()))
    }
}
