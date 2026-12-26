//! A `TeX` formula, as a paper's equation holds one: no dollar signs.

use alloc::{string::String, vec::Vec};

use losos_editor_core::{Call, Flaw, Hover, Language, Offers, Place};

mod commands;
mod document;
mod flaws;
mod spot;

pub(crate) use commands::Commands;
pub use document::TexFile;
use spot::Spot;

#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(new, get)]
pub struct Tex {
    text: String,
}

impl Language for Tex {
    fn place(&self) -> Place<'_> {
        Place::new(&self.text)
    }

    fn fence(&self) -> &'static str {
        "latex"
    }

    fn offers(&self, at: usize) -> Option<Offers> {
        let at = self.place().byte(at);
        let (from, offers) = match Spot::at(&self.text, at) {
            Spot::Command { from } => (from, Commands::read().offers()),
            Spot::Begins { from, closed } => (from, Commands::read().environments(closed)),
            Spot::Ends { from, open, closed } => (from, Commands::end(open?, closed)),
        };
        Some(Offers::new(self.place().range(from, at), offers))
    }

    fn hover(&self, at: usize) -> Option<Hover> {
        let word = Spot::word(&self.text, self.place().byte(at))?;
        let command = Commands::read().named(&self.text[word.clone()])?;
        let range = self.place().range(word.start, word.end);
        Some(Hover::new(range, command.shape(), command.about().clone()))
    }

    /// An argument stands in braces of its own, which say enough.
    fn call(&self, _at: usize) -> Option<Call> {
        None
    }

    fn flaws(&self) -> Vec<Flaw> {
        self.found()
    }
}
