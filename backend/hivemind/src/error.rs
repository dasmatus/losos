//! Why a hivemind step failed.

use core::fmt;

/// Every failure the core can report. None of them is retried here: the
/// caller decides whether to ask the other box again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// An object is not in the store.
    Missing,
    /// Sealed bytes did not open with this person's key.
    Unsealed,
    /// Opened bytes hash to another id than the one asked for.
    WrongId,
    /// Bytes that are not an object of this format.
    Malformed,
    /// A grant outside the minute it was made for.
    Expired,
    /// The store could not keep an object.
    Storage,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Missing => "the object is not here",
            Self::Unsealed => "the object does not open with this key",
            Self::WrongId => "the object does not match its id",
            Self::Malformed => "the object is not in hivemind's format",
            Self::Expired => "the grant is not live",
            Self::Storage => "the object could not be kept",
        })
    }
}

impl core::error::Error for Error {}
