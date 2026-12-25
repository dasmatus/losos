//! Words in a text, found whatever their case.

use alloc::string::ToString;

use rhai::{Array, Dynamic, ImmutableString};

/// One word or a list of them, as a rule gives them.
pub(crate) struct Words;

impl Words {
    /// How many times `word` stands in `text`. No word is never found.
    pub(crate) fn times(text: &str, word: &str) -> i64 {
        if word.is_empty() {
            return 0;
        }
        let found = text.to_lowercase().matches(&word.to_lowercase()).count();
        i64::try_from(found).unwrap_or(i64::MAX)
    }

    /// The same for every word of a list, in all. What is not a text, such
    /// as a number, counts as it is written.
    pub(crate) fn times_any(text: &str, words: &Array) -> i64 {
        words
            .iter()
            .map(|word| Self::times(text, &Self::written(word)))
            .sum()
    }

    fn written(word: &Dynamic) -> ImmutableString {
        word.clone()
            .into_immutable_string()
            .unwrap_or_else(|_| word.to_string().into())
    }
}
