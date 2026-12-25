//! A request the queue cannot take.

use alloc::string::String;
use core::fmt::{Display, Formatter, Result as Written};

/// A request the queue cannot take, in words the page shows as they are.
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(get)]
pub struct Refused {
    status: u16,
    message: String,
}

impl Refused {
    /// A refusal with this HTTP status and these words.
    #[must_use]
    pub fn new(status: u16, message: &str) -> Self {
        Self {
            status,
            message: message.into(),
        }
    }
}

impl Display for Refused {
    fn fmt(&self, out: &mut Formatter<'_>) -> Written {
        out.write_str(&self.message)
    }
}

impl core::error::Error for Refused {}
