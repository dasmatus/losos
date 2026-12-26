//! What fits where the cursor stands in a command, and what a word is.

use alloc::{string::String, vec::Vec};
use core::ops::Range;

use losos_editor_core::{Offer, Sort};

use super::{
    frame::Kind,
    scan::{Expects, Scan},
    word::{Given, Word},
};

#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(new)]
pub(super) struct Suggest<'a> {
    text: &'a str,
}

impl Suggest<'_> {
    pub(super) fn at(self, byte: usize) -> Option<(Range<usize>, Vec<Offer>)> {
        let range = self.letters(byte);
        let before = Scan::read(self.text.get(..range.start)?);
        if before.silent() {
            return None;
        }
        if self.is_variable(range.start) {
            return Some((range, self.variables()));
        }
        let code = !matches!(before.inside(), Some(Kind::Quotes | Kind::Value));
        let starts = code && before.expects() == Expects::Command;
        starts.then(|| (range, Word::all().map(Word::offer).collect()))
    }

    /// The word at a place, how it is written and the key of its meaning.
    pub(super) fn word(self, byte: usize) -> Option<(Range<usize>, String, String)> {
        let range = self.letters(byte);
        let name = self.text.get(range.clone())?;
        if self.is_variable(range.start) {
            let given = Given::all()
                .into_iter()
                .find(|given| given.name() == name)?;
            return Some((range, alloc::format!("${name}"), given.key()));
        }
        let before = Scan::read(self.text.get(..range.start)?);
        let word = Word::all().find(|word| word.name() == name)?;
        let code = !before.silent() && before.inside() != Some(Kind::Quotes);
        let stands = before.expects() == Expects::Command || word == Word::In;
        (code && stands).then(|| (range, word.shape().into(), word.key()))
    }

    fn letters(self, byte: usize) -> Range<usize> {
        let part = |letter: char| !(letter.is_alphanumeric() || letter == '_');
        let (before, after) = self.text.split_at(byte);
        let start = before.rfind(part).map_or(0, |at| {
            at + before[at..].chars().next().map_or(1, char::len_utf8)
        });
        start..byte + after.find(part).unwrap_or(after.len())
    }

    fn is_variable(self, start: usize) -> bool {
        let before = self.text.get(..start).unwrap_or_default();
        before.ends_with('$') || before.ends_with("${")
    }

    fn variables(self) -> Vec<Offer> {
        let scan = Scan::read(self.text);
        let own = scan.own().iter();
        let own = own.map(|name| Offer::plain(name, Sort::Own));
        own.chain(Given::all().into_iter().map(Given::offer))
            .collect()
    }
}
