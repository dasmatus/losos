//! What differs between the handbook's languages: the words that say nothing
//! about the subject, and how a word's endings come off.

use alloc::format;
use alloc::string::String;

/// A language the handbook is written in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    English,
    Slovak,
    German,
}

/// How many letters stay.
#[derive(Clone, Copy)]
enum Letters {
    /// English endings are known, so more of the word can stay.
    English = 7,
    /// Slovak and German words bend more, and earlier.
    Other = 5,
    /// Vowels at the end come off down to this many.
    Least = 3,
    /// What must be left when an English ending comes off.
    BeforeEnding = 4,
}

impl Language {
    /// The language of a page's code; English for any other.
    #[must_use]
    pub fn of(code: &str) -> Self {
        match code {
            "sk" => Language::Slovak,
            "de" => Language::German,
            _ => Language::English,
        }
    }

    /// This one, then the other two.
    #[must_use]
    pub fn then_the_others(self) -> [Language; 3] {
        match self {
            Language::English => [self, Language::Slovak, Language::German],
            Language::Slovak => [self, Language::English, Language::German],
            Language::German => [self, Language::English, Language::Slovak],
        }
    }

    /// The name of its file among the passages.
    #[must_use]
    pub fn file(self) -> String {
        format!("{}.json", self.code())
    }

    fn code(self) -> &'static str {
        match self {
            Language::English => "en",
            Language::Slovak => "sk",
            Language::German => "de",
        }
    }

    /// What the handbook is called.
    #[must_use]
    pub fn handbook(self) -> &'static str {
        match self {
            Language::English => "Handbook",
            Language::Slovak => "Príručka",
            Language::German => "Handbuch",
        }
    }

    /// Whether `word` (in lower case, without accents) says nothing about the
    /// subject: "how", "my", and what one asks a model to do with a text.
    pub(crate) fn is_filler(self, word: &str) -> bool {
        let words = match self {
            Language::English => include_str!("language/en.txt"),
            Language::Slovak => include_str!("language/sk.txt"),
            Language::German => include_str!("language/de.txt"),
        };
        words.split_ascii_whitespace().any(|known| known == word)
    }

    /// `word` without its endings, so that "backups" finds "backup".
    pub(crate) fn stem(self, word: &str) -> &str {
        let (short, most) = match self {
            Language::English => (Self::without_ending(word), Letters::English),
            _ => (word, Letters::Other),
        };
        let mut stem = Self::beginning(short, most as usize);
        while stem.chars().count() > Letters::Least as usize {
            let Some(shorter) = stem.strip_suffix(['a', 'e', 'i', 'o', 'u', 'y']) else {
                break;
            };
            stem = shorter;
        }
        stem
    }

    fn without_ending(word: &str) -> &str {
        if word.ends_with("ss") {
            return word;
        }
        ["ing", "ed", "es", "s"]
            .into_iter()
            .filter_map(|ending| word.strip_suffix(ending))
            .find(|left| left.chars().count() >= Letters::BeforeEnding as usize)
            .unwrap_or(word)
    }

    fn beginning(word: &str, letters: usize) -> &str {
        word.char_indices()
            .nth(letters)
            .map_or(word, |(end, _)| &word[..end])
    }
}

#[cfg(test)]
mod tests;
