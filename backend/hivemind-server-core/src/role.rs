//! What a box is to a person.

/// What this box is to a person.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// Their home box: the only one that keeps their hive for good.
    Home,
    /// A candidate the home box sent their data to while busy.
    Candidate,
    /// A folder every paired box holds and writes.
    Shared,
}

impl Role {
    /// The word the index keeps the role as.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Home => "home",
            Self::Candidate => "candidate",
            Self::Shared => "shared",
        }
    }
}
