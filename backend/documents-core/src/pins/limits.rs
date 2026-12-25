//! How much one listing or search holds.

/// The largest of each thing the picker shows or takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinLimit {
    /// Entries of one folder; the rest are left out and the answer says so.
    Entries,
    /// Repositories in one listing (one page).
    Repos,
    /// Results of one search of LosOS Cloud.
    Hits,
    /// Characters of search text.
    QueryChars,
}

impl PinLimit {
    #[must_use]
    pub const fn size(self) -> usize {
        match self {
            PinLimit::Entries => 500,
            PinLimit::Repos | PinLimit::Hits => 50,
            PinLimit::QueryChars => 100,
        }
    }
}
