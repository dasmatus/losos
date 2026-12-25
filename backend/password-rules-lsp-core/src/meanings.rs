//! The words' descriptions, which belong to whoever runs the server.

use alloc::string::String;

use losos_password_rules_core::Word;

/// Describes the words of the language to the person writing.
pub trait Meanings {
    /// What a word means, as one or two sentences.
    fn meaning(&self, word: Word) -> String;

    /// The language the editor speaks, such as `sk` or `de-AT`.
    fn speak(&mut self, locale: &str);
}
