//! Which way `speedrun mirror` copies.

/// The two copies between a `.git` and its store.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// From the `.git` into the store.
    Import,
    /// From the store into the `.git`, creating it when missing.
    Export,
}

impl Direction {
    #[must_use]
    pub fn verb(self) -> &'static str {
        match self {
            Direction::Import => "import",
            Direction::Export => "export",
        }
    }

    /// The arguments before the store's path and the repository's.
    #[must_use]
    pub fn args(self) -> [&'static str; 3] {
        ["mirror", self.verb(), "--store"]
    }
}
