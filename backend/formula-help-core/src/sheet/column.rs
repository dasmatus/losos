//! A column of the sheet and how a formula writes it.

use alloc::{
    format,
    string::{String, ToString},
};

use super::Table;

/// A column, by the name people gave it and by its letter.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, new)]
pub(crate) struct Column {
    name: String,
    letter: String,
    /// Whether it holds formulas, which another formula cannot read.
    formulas: bool,
    /// Whether it holds words, which are no number to add up.
    text: bool,
}

impl Column {
    /// The letters of a place from 0: `A`, `Z`, `AA`.
    pub(crate) fn letters(place: usize) -> String {
        let last = char::from(b'A' + u8::try_from(place % 26).unwrap_or(0));
        match place / 26 {
            0 => last.to_string(),
            more => format!("{}{last}", Column::letters(more - 1)),
        }
    }

    /// How a formula writes it: its name where that can stand in one.
    pub(crate) fn written(&self, table: &Table) -> &str {
        let plain = |letter: char| letter.is_ascii_alphabetic() || letter == '_';
        let words = ["AND", "OR", "NOT", "TRUE", "FALSE"];
        let taken = words
            .iter()
            .any(|word| self.name.eq_ignore_ascii_case(word))
            || table.named(&self.name).is_some_and(|first| first != self);
        if self.name.is_empty() || !self.name.chars().all(plain) || taken {
            &self.letter
        } else {
            &self.name
        }
    }

    /// A text that names it by `name`, with its other name after it:
    /// `B: Unit price`, `Price3: B3`.
    pub(crate) fn shape(&self, text: &str, name: &str) -> String {
        let row = text.get(name.len()..).unwrap_or_default();
        if name.eq_ignore_ascii_case(&self.name) {
            format!("{text}: {}{row}", self.letter)
        } else {
            format!("{text}: {}", self.name)
        }
    }
}
