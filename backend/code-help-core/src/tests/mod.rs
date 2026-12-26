//! What an editor is told, at a `|` in a file.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};

use losos_editor_core::{Language, Offer};

use crate::{Draft, Format};

mod blocks;
mod calls;
mod expressions;
mod flaws;
mod markup;
mod names;
mod notes;
mod pages;
mod scripts;

/// A file with a `|` where the cursor stands.
struct Written {
    draft: Draft,
    at: usize,
}

impl Written {
    fn new(format: &str, text: &str) -> Written {
        let at = text.find('|').unwrap_or(text.len());
        let files = ["index.html", "style.css", "data.json"];
        let files = files.iter().map(ToString::to_string).collect();
        let format = Format::named(format).unwrap_or(Format::Css);
        Written {
            draft: Draft::new(format, text.replacen('|', "", 1), files),
            at: text[..at].encode_utf16().count(),
        }
    }

    fn offers(&self) -> Vec<Offer> {
        let offers = self.draft.offers(self.at);
        offers.map_or_default(|offers| offers.offers().clone())
    }

    fn names(&self) -> Vec<String> {
        let offers = self.offers();
        offers.iter().map(|offer| offer.name().clone()).collect()
    }

    fn offer(&self, name: &str) -> Option<Offer> {
        let mut offers = self.offers().into_iter();
        offers.find(|offer| offer.name() == name)
    }

    fn has(&self, name: &str) -> bool {
        self.offer(name).is_some()
    }

    /// What the word at the cursor is.
    fn shape(&self) -> Option<String> {
        Some(self.draft.hover(self.at)?.shape().clone())
    }

    /// The marked letters, each with what is said about them.
    fn flaws(&self) -> Vec<(String, String)> {
        let place = self.draft.place();
        let text = self.draft.text();
        let flaws = self.draft.flaws();
        let flaws = flaws.iter().map(|flaw| {
            let range = place.byte(flaw.range().start)..place.byte(flaw.range().end);
            (text[range].to_string(), flaw.says().clone())
        });
        flaws.collect()
    }
}
