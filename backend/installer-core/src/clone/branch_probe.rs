//! Whether the remote has the release channel the box will follow.

use alloc::format;
use alloc::string::String;

/// One question to a remote: does it have this branch?
///
/// A fork, a local copy, or the first hours before the first cut have no
/// channels. The installer then clones the default branch and the box's
/// first nightly update moves it to the channel.
#[derive(Debug, Clone)]
pub struct BranchProbe<'text> {
    url: &'text str,
    branch: &'text str,
    reference: String,
}

impl<'text> BranchProbe<'text> {
    /// Ask `url` about `branch`.
    #[must_use]
    pub fn new(url: &'text str, branch: &'text str) -> Self {
        Self {
            url,
            branch,
            reference: format!("refs/heads/{branch}"),
        }
    }

    /// The arguments of the `git` that asks.
    #[must_use]
    pub fn args(&self) -> [&str; 5] {
        [
            "ls-remote",
            "--exit-code",
            "--heads",
            self.url,
            &self.reference,
        ]
    }

    /// Whether git's exit code says the remote answered without the branch.
    /// Anything else, an unreachable host included, is left to the clone
    /// and its retries.
    #[must_use]
    pub fn missing(code: Option<i32>) -> bool {
        code == Some(2)
    }

    /// The line for a missing branch.
    #[must_use]
    pub fn note(&self) -> String {
        format!(
            "losos-install: {} has no branch {}; cloning its default branch",
            self.url, self.branch
        )
    }
}

#[cfg(test)]
mod tests;
