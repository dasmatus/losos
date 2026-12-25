//! A request the builder turns down.

use alloc::string::String;
use core::fmt;

/// A request the builder turns down, with the sentence for the owner.
#[derive(Debug, losos_fields::Fields)]
#[fields(get, take(message))]
pub struct Refused {
    status: u16,
    message: String,
}

impl Refused {
    /// An answer of `status` that says `message`.
    pub fn new(status: u16, message: impl Into<String>) -> Refused {
        Refused {
            status,
            message: message.into(),
        }
    }

    /// A build this box does not know.
    pub(crate) fn unknown_build() -> Refused {
        Refused::new(404, "no such build")
    }
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl core::error::Error for Refused {}
