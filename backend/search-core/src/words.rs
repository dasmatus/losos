//! Text as the words a search compares: letters and digits, in lower case
//! and without accents, so `danove` finds `Daňové`.

use alloc::string::String;
use alloc::vec::Vec;
use core::ops::Range;
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

/// The most of a word that is kept, so a file of encoded data does not fill
/// the index. A typed word is cut to the same length.
#[derive(Debug, Clone, Copy)]
enum Longest {
    Characters = 64,
}

/// One word, and where it stands in its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Word {
    plain: String,
    place: Range<usize>,
}

impl Word {
    /// The word as it is compared.
    #[must_use]
    pub fn into_plain(self) -> String {
        self.plain
    }

    /// The bytes of the text it stands in.
    #[must_use]
    pub fn place(&self) -> Range<usize> {
        self.place.clone()
    }
}

/// The words of a text, first to last.
pub struct Words<'text> {
    text: &'text str,
    from: usize,
}

impl<'text> Words<'text> {
    #[must_use]
    pub fn of(text: &'text str) -> Self {
        Self { text, from: 0 }
    }

    /// The word without accents, in lower case.
    fn plain(word: &str) -> String {
        let most = Longest::Characters as usize;
        if word.is_ascii() {
            return word[..word.len().min(most)].to_ascii_lowercase();
        }
        word.nfd()
            .flat_map(char::to_lowercase)
            .filter(|letter| !is_combining_mark(*letter))
            // A sigma at the end of a Greek word is the same letter.
            .map(|letter| if letter == 'ς' { 'σ' } else { letter })
            .take(most)
            .collect()
    }
}

impl Iterator for Words<'_> {
    type Item = Word;

    fn next(&mut self) -> Option<Word> {
        loop {
            let rest = &self.text[self.from..];
            let start = self.from + rest.find(char::is_alphanumeric)?;
            let rest = &self.text[start..];
            let length = rest
                .find(|letter: char| !letter.is_alphanumeric() && !is_combining_mark(letter))
                .unwrap_or(rest.len());
            self.from = start + length;
            let plain = Self::plain(&rest[..length]);
            if !plain.is_empty() {
                return Some(Word {
                    plain,
                    place: start..self.from,
                });
            }
        }
    }
}

/// What one typed word asks for. `tax_du` is two words that stand next to
/// each other, the last of them the beginning of one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wanted {
    whole: Vec<String>,
    beginning: String,
}

impl Wanted {
    /// None when `typed` has no letter or digit.
    #[must_use]
    pub fn from_typed(typed: &str) -> Option<Self> {
        let mut whole: Vec<String> = Words::of(typed).map(|word| word.plain).collect();
        let beginning = whole.pop()?;
        Some(Self { whole, beginning })
    }

    /// What a search asks for, each thing once.
    #[must_use]
    pub fn from_terms(terms: &[String]) -> Vec<Self> {
        let mut wanted = Vec::new();
        for ask in terms.iter().filter_map(|term| Self::from_typed(term)) {
            if !wanted.contains(&ask) {
                wanted.push(ask);
            }
        }
        wanted
    }

    /// The words before the last, which must be there whole.
    #[must_use]
    pub fn whole(&self) -> &[String] {
        &self.whole
    }

    /// What the last word begins with.
    #[must_use]
    pub fn beginning(&self) -> &str {
        &self.beginning
    }

    /// How many words in a row it asks for.
    #[must_use]
    pub fn parts(&self) -> usize {
        self.whole.len() + 1
    }

    /// Whether the last of `words` are the ones asked for.
    #[must_use]
    pub fn ends(&self, words: &[Word]) -> bool {
        let Some(from) = words.len().checked_sub(self.parts()) else {
            return false;
        };
        let Some((last, before)) = words[from..].split_last() else {
            return false;
        };
        last.plain.starts_with(&self.beginning)
            && before.iter().map(|word| &word.plain).eq(&self.whole)
    }
}

#[cfg(test)]
mod tests;
