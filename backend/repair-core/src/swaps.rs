//! Replacing many words of a text in one pass, so that nothing put in is
//! ever replaced again.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;

/// One word and what takes its place.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Swap {
    word: String,
    with: String,
    /// Only where it is not part of a longer word.
    whole: bool,
}

/// The words of one pass, the longest first.
#[derive(Debug, Clone, Default)]
pub(crate) struct Swaps(Vec<Swap>);

impl Swaps {
    pub(crate) fn add(&mut self, word: &str, with: String, whole: bool) {
        if word.is_empty() {
            return;
        }
        let at = self.0.partition_point(|swap| swap.word.len() >= word.len());
        let word = word.to_owned();
        self.0.insert(at, Swap { word, with, whole });
    }

    pub(crate) fn over(&self, text: &str) -> String {
        let mut out = String::new();
        let mut before: Option<char> = None;
        let mut rest = text;
        while let Some(letter) = rest.chars().next() {
            if let Some(swap) = self.0.iter().find(|swap| swap.fits(before, rest)) {
                out.push_str(&swap.with);
                before = swap.word.chars().next_back();
                rest = &rest[swap.word.len()..];
            } else {
                out.push(letter);
                before = Some(letter);
                rest = &rest[letter.len_utf8()..];
            }
        }
        out
    }
}

impl Swap {
    fn fits(&self, before: Option<char>, rest: &str) -> bool {
        rest.strip_prefix(self.word.as_str()).is_some_and(|after| {
            !self.whole || !(Self::joins(before) || Self::joins(after.chars().next()))
        })
    }

    fn joins(letter: Option<char>) -> bool {
        letter.is_some_and(|letter| letter.is_alphanumeric() || letter == '_')
    }
}
