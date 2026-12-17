//! Why a document could not be read.

use crate::{Place, Problem, MAX_NESTING, MAX_SOURCE};
use serde::Serialize;

/// A document that could not be read at all.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum Error {
    /// Not valid MDX (an unclosed `<`, an unbalanced `{`). The editor shows
    /// it where it is.
    Syntax { place: Place, message: String },
    /// Over [`MAX_SOURCE`].
    TooLarge { bytes: usize },
    /// Nested deeper than [`MAX_NESTING`]: quotes in quotes, elements in
    /// elements. The parser recurses, and a stack (1 MiB in WebAssembly)
    /// is finite.
    TooDeep { place: Place },
    /// An export was asked for, and the document has these problems.
    Refused(Vec<Problem>),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Syntax { place, message } => {
                write!(f, "line {}, column {}: {message}", place.line, place.column)
            }
            Error::TooLarge { bytes } => {
                write!(f, "the document is {bytes} bytes, over {MAX_SOURCE}")
            }
            Error::TooDeep { place } => write!(
                f,
                "line {}: nested more than {MAX_NESTING} levels deep",
                place.line
            ),
            Error::Refused(problems) => {
                let first = problems.first().map_or("", |p| p.message.as_str());
                write!(f, "{} problem(s), first: {first}", problems.len())
            }
        }
    }
}

impl std::error::Error for Error {}
