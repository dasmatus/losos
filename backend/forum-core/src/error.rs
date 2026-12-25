//! What can go wrong, in words the pages and the API show.

use alloc::string::{String, ToString};
use core::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// The request is wrong; the text says how.
    Invalid(String),
    NotFound,
    /// The person may not do that.
    Forbidden,
    /// Something else, logged and shown as a failure.
    Store(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Invalid(text) | Error::Store(text) => f.write_str(text),
            Error::NotFound => f.write_str("not found"),
            Error::Forbidden => f.write_str("not allowed"),
        }
    }
}

/// A library's own error, the database's above all, is a failure of the
/// store. [`Error`] itself is no [`core::error::Error`], or this would
/// overlap with `From<Error> for Error`.
impl<Cause: core::error::Error> From<Cause> for Error {
    fn from(cause: Cause) -> Self {
        Error::Store(cause.to_string())
    }
}

pub type Result<T> = core::result::Result<T, Error>;

#[test]
fn a_librarys_error_is_a_failure_of_the_store() {
    let cause = "x".parse::<i64>().unwrap_err();
    let text = cause.to_string();
    assert_eq!(Error::from(cause), Error::Store(text.clone()));
    assert_eq!(Error::Store(text.clone()).to_string(), text);
    assert_eq!(Error::NotFound.to_string(), "not found");
    assert_eq!(Error::Forbidden.to_string(), "not allowed");
}
