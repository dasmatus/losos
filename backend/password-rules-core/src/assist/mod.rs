//! Help while somebody writes rules: what can stand at the cursor, what a
//! word means, what a call wants and which rules a script holds. The admin
//! pages' editor and `losos lsp` show the same answers from here.

mod dictionary;
mod explain;
mod kind;
mod names;
mod reader;
mod snippet;
mod suggest;
mod types;
mod written;

pub use dictionary::Word;
pub use kind::Kind;
pub use written::Written;

use losos_editor_core::Place;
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
}
