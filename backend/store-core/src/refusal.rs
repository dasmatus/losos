//! What the store answers a caller it turns away.

use alloc::string::String;

/// A request the caller can fix by sending a different one: 400 with the
/// sentence, never a journal-only 500.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct Invalid(pub String);

/// The caller is signed in but may not do this: 403.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct Forbidden(pub String);

/// An id or token that is not on this box: 404.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct Missing(pub String);

impl Invalid {
    /// The id is well formed, but nothing in the store has it any more.
    #[must_use]
    pub fn not_offered() -> Self {
        Self("the catalog no longer offers that item".into())
    }
}
