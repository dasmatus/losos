//! A stylesheet: the box's colours in `var(` and the widget's files in
//! `url(`.

use alloc::{string::String, vec::Vec};
use core::ops::Range;

use losos_editor_core::{Hover, Offers, Sort};

use crate::answer::Within;
use crate::api::Api;

#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(new)]
pub(crate) struct Style<'a> {
    text: &'a str,
    within: Within<'a>,
    files: &'a [String],
}

impl Style<'_> {
    fn in_name(letter: char) -> bool {
        letter.is_alphanumeric() || matches!(letter, '-' | '_' | '.')
    }

    /// The name around a byte.
    fn name(&self, at: usize) -> Range<usize> {
        let (before, after) = self.text.split_at_checked(at).unwrap_or((self.text, ""));
        let start = before.trim_end_matches(Self::in_name).len();
        let end = after.find(|letter| !Self::in_name(letter));
        start..at + end.unwrap_or(after.len())
    }

    pub(crate) fn offers(&self, at: usize) -> Option<Offers> {
        let from = self.name(at).start;
        let before = self.text.get(..from)?.trim_end();
        let offers = if before.ends_with("var(") {
            Within::texts(&Api::colours(), Sort::Colour, Api::colour_about)
        } else if before.trim_end_matches(['"', '\'']).ends_with("url(") {
            let shown =
                |file: &&String| !matches!(Self::ending(file), "html" | "css" | "js" | "mjs");
            let files: Vec<String> = self.files.iter().filter(shown).cloned().collect();
            Within::texts(&files, Sort::File, |_| None)
        } else {
            return None;
        };
        self.within.offers(from, at, offers)
    }

    fn ending(file: &str) -> &str {
        file.rsplit_once('.').map_or("", |(_, ending)| ending)
    }

    pub(crate) fn hover(&self, at: usize) -> Option<Hover> {
        let name = self.name(at);
        let word = self.text.get(name.clone())?;
        let about = Api::colour_about(word)?;
        Some(Hover::new(
            self.within.range(&name),
            word.into(),
            Some(about),
        ))
    }
}
