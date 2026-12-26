//! A JSON file. It says nothing about what belongs in it, so help comes from
//! the file itself: the names its other objects use, and their values.

use alloc::{string::String, vec::Vec};

use losos_editor_core::{Call, Flaw, Hover, Language, Offers, Part, Place};

mod check;
mod outline;
mod reader;
mod slip;
mod suggest;
mod token;

use check::Check;
use outline::Outline;
pub(crate) use slip::Slip;
use suggest::Suggest;

/// A JSON file being written.
#[derive(Debug, losos_fields::Fields)]
#[fields(new)]
pub struct JsonFile {
    text: String,
}

impl Language for JsonFile {
    fn place(&self) -> Place<'_> {
        Place::new(&self.text)
    }

    fn fence(&self) -> &'static str {
        "json"
    }

    fn offers(&self, at: usize) -> Option<Offers> {
        let place = self.place();
        let outline = Outline::read(&self.text);
        let (range, offers) = Suggest::new(&self.text, &outline).at(place.byte(at))?;
        Some(Offers::new(place.range(range.start, range.end), offers))
    }

    fn hover(&self, _at: usize) -> Option<Hover> {
        None
    }

    fn call(&self, _at: usize) -> Option<Call> {
        None
    }

    fn flaws(&self) -> Vec<Flaw> {
        Check::new(&self.text).flaws()
    }

    /// The names of the outermost object.
    fn parts(&self) -> Vec<Part> {
        let outline = Outline::read(&self.text);
        let outer = outline.fields().iter().filter(|field| field.path() == "");
        outer
            .map(|field| {
                let range = field.name_range();
                let range = self.place().range(range.start, field.end());
                Part::new(field.name().clone(), range)
            })
            .collect()
    }
}
