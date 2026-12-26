//! A Nix file that sets `losos.*` options, above all the box's own
//! `modules/overrides.nix`.

use alloc::{string::String, sync::Arc, vec::Vec};

use losos_editor_core::{Call, Flaw, Hover, Language, Offers, Part, Place};
use losos_state_core::options::{Alias, OptionsDoc};

mod fit;
mod flaws;
mod offers;
mod slip;
mod statement;
mod token;
mod words;

use flaws::Check;
use offers::Suggest;
pub(crate) use slip::Slip;
use statement::File;
pub(crate) use words::About;
use words::Told;

/// How much of a file has to be settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    /// All of it: `overrides.nix`, which lososd checks before it writes it.
    Whole,
    /// Some of it: any other Nix file, in which no mistakes are looked for.
    Part,
}

/// A Nix file being written, on a box with these options.
#[derive(Debug, losos_fields::Fields)]
#[fields(new)]
pub struct NixFile {
    options: Arc<OptionsDoc>,
    text: String,
    reach: Reach,
}

impl Language for NixFile {
    fn place(&self) -> Place<'_> {
        Place::new(&self.text)
    }

    fn fence(&self) -> &'static str {
        "nix"
    }

    fn offers(&self, at: usize) -> Option<Offers> {
        let place = self.place();
        let byte = place.byte(at);
        let file = File::read(&self.text);
        let found = Suggest::new(&self.options, &self.text, &file).at(byte)?;
        let (range, offers) = found;
        Some(Offers::new(place.range(range.start, range.end), offers))
    }

    fn hover(&self, at: usize) -> Option<Hover> {
        let place = self.place();
        let byte = place.byte(at);
        let file = File::read(&self.text);
        let statement = file
            .statements()
            .iter()
            .find(|statement| statement.key().start <= byte && byte < statement.key().end)?;
        let option = self
            .options
            .find(Alias::canonical(statement.name(&self.text)?))?;
        let told = Told::new(option);
        let key = statement.key();
        let range = place.range(key.start, key.end);
        Some(Hover::new(range, told.shape(), told.about()))
    }

    fn call(&self, _at: usize) -> Option<Call> {
        None
    }

    fn flaws(&self) -> Vec<Flaw> {
        match self.reach {
            Reach::Whole => Check::new(&self.options, &self.text).flaws(),
            Reach::Part => Vec::new(),
        }
    }

    fn parts(&self) -> Vec<Part> {
        let file = File::read(&self.text);
        let named = file.statements().iter().filter_map(|statement| {
            let name = statement.name(&self.text)?;
            let whole = statement.whole();
            Some(Part::new(
                name.into(),
                self.place().range(whole.start, whole.end),
            ))
        });
        named.collect()
    }
}
