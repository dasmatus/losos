//! What an editor shows: suggestions, a word's meaning, a call's arguments
//! and the rules of the script.

use alloc::{string::String, vec::Vec};
use core::ops::Range;

use super::dictionary::Word;
use super::kind::Sort;

/// One suggestion.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(name, shape, snippet), copy(sort, word), build)]
pub struct Offer {
    name: String,
    sort: Sort,
    /// As documentation writes it.
    shape: String,
    /// What choosing it writes, with `${1:…}` where something is filled in.
    snippet: String,
    /// The word its description is kept under; the script's own have none.
    word: Option<Word>,
}

/// The suggestions at a place, and the letters they replace.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, new)]
pub struct Offers {
    range: Range<usize>,
    offers: Vec<Offer>,
}

/// What a word under the pointer is.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(range, shape), copy(word), new)]
pub struct Hover {
    range: Range<usize>,
    shape: String,
    word: Option<Word>,
}

/// The call around a place, and which argument is being written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(argument, at), copy(word), new)]
pub struct Call {
    word: Word,
    argument: usize,
    /// Where its name stands.
    at: usize,
}

/// A rule of the script.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, new)]
pub struct Sentence {
    says: String,
    range: Range<usize>,
}
