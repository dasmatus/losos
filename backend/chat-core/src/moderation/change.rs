//! What a change to the document came to, for the log and the answer.

use alloc::string::String;
use alloc::vec::Vec;

/// What became of a report someone filed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Filed {
    /// The document changed: the report's id and what the log says of it.
    New { id: String, words: String },
    /// The same person reported the same thing before; that report's id.
    Repeat(String),
}

/// The holds that ended by themselves, by name.
#[derive(Debug, Default, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, edit)]
pub struct Lifted {
    unmuted: Vec<String>,
    /// Those whose account is open again.
    back: Vec<String>,
}

impl Lifted {
    /// Whether nothing ended, so the document is as it was.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.unmuted.is_empty() && self.back.is_empty()
    }
}
