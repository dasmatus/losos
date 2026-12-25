//! Help while somebody writes rules: what can stand at the cursor, what a
//! word means, what a call wants and which rules a script holds. The admin
//! pages' editor and `losos lsp` show the same answers from here.

mod dictionary;
mod explain;
mod kind;
mod names;
mod offer;
mod place;
mod reader;
mod snippet;
mod suggest;
mod types;

pub use dictionary::Word;
pub use kind::{Kind, Sort};
pub use offer::{Call, Hover, Offer, Offers, Sentence};
pub use place::Place;

use reader::Reader;

/// A script being written, read as far as it can be. Places in it are
/// offsets in UTF-16 units, as browsers and editors count.
#[derive(Debug)]
pub struct Assist<'a> {
    place: Place<'a>,
    reader: Reader<'a>,
}

impl<'a> Assist<'a> {
    #[must_use]
    pub fn new(script: &'a str) -> Assist<'a> {
        Assist {
            place: Place::new(script),
            reader: Reader::new(script),
        }
    }

    /// Between lines and offsets of this script.
    #[must_use]
    pub fn place(&self) -> &Place<'a> {
        &self.place
    }
}
