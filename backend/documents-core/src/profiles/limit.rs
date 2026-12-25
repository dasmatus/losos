//! How much of each thing a profile takes.

/// The most of one thing, in entries or in characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Limit {
    Pronouns = 40,
    /// The line about a person.
    About = 160,
    /// Accolades on one page.
    Accolades = 24,
    Emblem = 16,
    Title = 60,
    Note = 200,
    Words = 2000,
}

impl Limit {
    #[must_use]
    pub fn size(self) -> usize {
        self as usize
    }
}
