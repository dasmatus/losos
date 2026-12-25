//! A refusal the owner can do something about.

use alloc::string::String;

/// A request the owner can fix by sending a different one; the HTTP layer
/// answers it as a 400 carrying the sentence.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct Invalid(pub String);

impl Invalid {
    pub fn new(message: impl Into<String>) -> Self {
        Invalid(message.into())
    }
}
