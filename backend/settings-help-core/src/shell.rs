//! A command line of a job, which the box runs with `sh -c`.

use alloc::{string::String, vec::Vec};

use losos_editor_core::{Call, Flaw, Hover, Language, Offers, Part, Place};

mod frame;
mod scan;
mod slip;
mod suggest;
mod word;

use scan::Scan;
pub(crate) use slip::Slip;
use suggest::Suggest;
pub(crate) use word::{Given, Word};

/// Shell being written.
#[derive(Debug, losos_fields::Fields)]
#[fields(new)]
pub struct Command {
    text: String,
}

impl Language for Command {
    fn place(&self) -> Place<'_> {
        Place::new(&self.text)
    }

    fn fence(&self) -> &'static str {
        "sh"
    }

    fn offers(&self, at: usize) -> Option<Offers> {
        let place = self.place();
        let (range, offers) = Suggest::new(&self.text).at(place.byte(at))?;
        Some(Offers::new(place.range(range.start, range.end), offers))
    }

    fn hover(&self, at: usize) -> Option<Hover> {
        let place = self.place();
        let (range, shape, about) = Suggest::new(&self.text).word(place.byte(at))?;
        let range = place.range(range.start, range.end);
        Some(Hover::new(range, shape, Some(about)))
    }

    fn call(&self, _at: usize) -> Option<Call> {
        None
    }

    /// The first thing that keeps the shell from reading it.
    fn flaws(&self) -> Vec<Flaw> {
        let scan = Scan::read(&self.text);
        let found = scan.flaw().iter();
        found
            .map(|(range, slip, holes)| {
                let range = self.place().range(range.start, range.end);
                Flaw::refused(range, &slip.key(), holes.clone())
            })
            .collect()
    }

    fn parts(&self) -> Vec<Part> {
        Vec::new()
    }
}
