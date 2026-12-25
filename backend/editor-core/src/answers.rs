//! Suggestions, a word's meaning, a call's arguments and the parts of a
//! text. Places are offsets in UTF-16 units, as browsers and editors count.

use alloc::{string::String, vec::Vec};
use core::ops::Range;

use crate::Sort;

/// One suggestion.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(name, shape, snippet, about), copy(sort), build)]
pub struct Offer {
    name: String,
    sort: Sort,
    /// As documentation writes it.
    shape: String,
    /// What choosing it writes, with `${1:…}` where something is filled in.
    snippet: String,
    /// The key of its description; a text's own names have none.
    about: Option<String>,
}

/// The suggestions at a place, and the letters they replace.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, new, parts)]
pub struct Offers {
    range: Range<usize>,
    offers: Vec<Offer>,
}

/// What a word under the pointer is.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, new)]
pub struct Hover {
    range: Range<usize>,
    shape: String,
    about: Option<String>,
}

/// The call around a place, and which argument is being written.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, build)]
pub struct Call {
    /// Where its name stands.
    at: usize,
    name: String,
    takes: Vec<String>,
    gives: String,
    argument: usize,
    about: Option<String>,
}

/// A part of a text with a name of its own, for an editor's outline.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, new)]
pub struct Part {
    says: String,
    range: Range<usize>,
}

impl Offer {
    /// A suggestion that writes its own name and has no description.
    #[must_use]
    pub fn plain(name: &str, sort: Sort) -> Offer {
        Offer {
            name: name.into(),
            sort,
            shape: name.into(),
            snippet: name.into(),
            about: None,
        }
    }
}
