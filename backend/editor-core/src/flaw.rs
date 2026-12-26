//! A mistake in a text.

use alloc::{string::String, vec::Vec};
use core::ops::Range;

/// How bad a mistake is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    /// The text does not work with it.
    Error,
    /// The text works, but likely not as meant.
    Warning,
}

impl Severity {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
        }
    }

    /// The Language Server Protocol's number for it.
    #[must_use]
    pub fn number(self) -> u8 {
        match self {
            Severity::Error => 1,
            Severity::Warning => 2,
        }
    }
}

/// A mistake, and what is wrong there.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(range, says, holes), copy(severity, translated))]
pub struct Flaw {
    range: Range<usize>,
    severity: Severity,
    /// A sentence, or the key of one when `translated`.
    says: String,
    translated: bool,
    /// What goes into the sentence's `{name}` places.
    holes: Vec<(&'static str, String)>,
}

impl Flaw {
    /// One a checker words itself, in English.
    #[must_use]
    pub fn error(range: Range<usize>, says: &str) -> Flaw {
        Flaw {
            range,
            severity: Severity::Error,
            says: says.into(),
            translated: false,
            holes: Vec::new(),
        }
    }

    /// One the text does not work with, worded in the web catalogue under
    /// `key`.
    #[must_use]
    pub fn refused(range: Range<usize>, key: &str, holes: Vec<(&'static str, String)>) -> Flaw {
        Flaw {
            severity: Severity::Error,
            ..Flaw::warning(range, key, holes)
        }
    }

    /// One worded in the web catalogue under `key`.
    #[must_use]
    pub fn warning(range: Range<usize>, key: &str, holes: Vec<(&'static str, String)>) -> Flaw {
        Flaw {
            range,
            severity: Severity::Warning,
            says: key.into(),
            translated: true,
            holes,
        }
    }
}
