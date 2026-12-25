//! Why a call was refused, and the status it answers.

use crate::sieve::Invalid;
use alloc::string::String;

/// A request the page cannot have, in words it shows as they are, and what
/// the journal gets when the words are not the whole story.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, with(detail), build)]
pub struct Refused {
    status: u16,
    message: String,
    /// A word the page says the refusal by in its own language.
    code: Option<&'static str>,
    detail: Option<String>,
}

impl core::fmt::Display for Refused {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.message)
    }
}

impl From<Invalid> for Refused {
    fn from(invalid: Invalid) -> Self {
        Refused {
            status: 400,
            message: invalid.into_reason(),
            code: None,
            detail: None,
        }
    }
}
