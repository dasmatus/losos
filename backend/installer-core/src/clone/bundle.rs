//! The repository as one file on the medium, in place of a clone.

/// A medium's `speedrun bundle` of the repository.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bundle<'text>(&'text str);

impl<'text> Bundle<'text> {
    /// The bundle a flake URL names: `speedrun+file:///path`. Any other URL
    /// is a Git repository.
    #[must_use]
    pub fn of(url: &'text str) -> Option<Self> {
        url.strip_prefix("speedrun+file://")
            .filter(|path| path.starts_with('/'))
            .map(Self)
    }

    /// The arguments of the `speedrun` that writes the files into `work`.
    #[must_use]
    pub fn args(self, work: &'text str) -> [&'text str; 4] {
        ["bundle", "extract", self.0, work]
    }
}

#[cfg(test)]
mod tests;
