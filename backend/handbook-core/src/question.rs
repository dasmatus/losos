//! A question as the words that are looked for.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use losos_search_core::words::{Word, Words};

use crate::Language;

/// What a question asks about.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub(crate) struct Question {
    /// Its words without the filler, each once.
    words: Vec<String>,
    /// Two words that stand side by side, joined: "back up" is "backup".
    joined: Vec<String>,
    /// It says "LosOS" or "box", so it is about the box.
    names_the_box: bool,
}

impl Question {
    pub(crate) fn of(text: &str, language: Language) -> Self {
        let plain: Vec<String> = Self::plain(text).collect();
        let mut words = Vec::new();
        for word in Self::stems(text, language) {
            if !words.contains(&word) {
                words.push(word);
            }
        }
        let mut joined = Vec::new();
        for pair in plain.windows(2) {
            let both = format!("{}{}", pair[0], pair[1]);
            let stem = language.stem(&both).to_string();
            if !words.contains(&stem) && !joined.contains(&stem) {
                joined.push(stem);
            }
        }
        Self {
            words,
            joined,
            names_the_box: plain
                .iter()
                .any(|word| word.starts_with("losos") || word.starts_with("box")),
        }
    }

    /// Every word of `text`, single letters aside.
    fn plain(text: &str) -> impl Iterator<Item = String> + '_ {
        Words::of(text)
            .map(Word::into_plain)
            .filter(|word| word.chars().nth(1).is_some())
    }

    /// The words of `text` that say something, without their endings.
    pub(crate) fn stems(text: &str, language: Language) -> impl Iterator<Item = String> + '_ {
        Self::plain(text)
            .filter(move |word| !language.is_filler(word))
            .map(move |word| language.stem(&word).to_string())
    }

    /// All that is looked for, the joined pairs last.
    pub(crate) fn wanted(&self) -> impl Iterator<Item = &String> {
        self.words.iter().chain(&self.joined)
    }
}

#[cfg(test)]
mod tests;
