//! The words a picked name starts with.

use alloc::vec::Vec;

/// The adjectives a picked name starts with, in the data file's order.
#[derive(losos_fields::Fields)]
#[fields(names(value), get)]
pub(super) struct Adjectives(Vec<&'static str>);

impl Adjectives {
    /// Every word of the data file: comments and blank lines are skipped.
    pub(super) fn listed() -> Self {
        Self(
            include_str!("adjectives.txt")
                .lines()
                .map(str::trim)
                .filter(|word| !word.is_empty() && !word.starts_with('#'))
                .collect(),
        )
    }

    pub(super) fn holds(&self, word: &str) -> bool {
        self.0.contains(&word)
    }

    /// The words `taken` does not match.
    pub(super) fn without(mut self, taken: impl Fn(&str) -> bool) -> Self {
        self.0.retain(|word| !taken(word));
        self
    }

    /// The word a random number falls on, `None` when there is no word.
    pub(super) fn drawn(&self, draw: u64) -> Option<&'static str> {
        let count = u64::try_from(self.0.len()).ok()?;
        let index = usize::try_from(draw.checked_rem(count)?).ok()?;
        self.0.get(index).copied()
    }
}
