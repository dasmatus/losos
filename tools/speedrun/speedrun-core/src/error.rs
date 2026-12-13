use alloc::string::String;
use core::fmt;

use crate::hash::ObjectId;

/// The core's failures. Messages are `&'static str` on purpose: the
/// core allocates only for data, never for diagnostics, and the CLI
/// wraps these in a miette report with the path or id attached.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    Missing(ObjectId),
    Corrupt(&'static str),
    /// The input ended mid-item: a streaming parser needs more
    /// bytes before it can decide. Never produced at true EOF,
    /// where the same spots report `Corrupt`.
    Incomplete,
    WrongKind {
        want: &'static str,
        got: &'static str,
    },
    InvalidPath(String),
    /// A store failure. The message is the host error's text,
    /// supplied by the (std) store implementation; the core itself
    /// never manufactures one.
    Io(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Missing(id) => write!(f, "missing object {}", id.to_hex()),
            Error::Corrupt(why) => write!(f, "corrupt object: {why}"),
            Error::Incomplete => write!(f, "incomplete input"),
            Error::WrongKind { want, got } => {
                write!(f, "expected a {want} object, got {got}")
            }
            Error::InvalidPath(p) => write!(f, "invalid path {p:?}"),
            Error::Io(m) => write!(f, "object store i/o: {m}"),
        }
    }
}

impl core::error::Error for Error {}

pub type Result<T> = core::result::Result<T, Error>;
