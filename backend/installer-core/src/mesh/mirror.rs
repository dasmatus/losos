//! Git's arguments for the mirror's one branch.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// The mirror and the branch the mesh keeps its configuration on.
#[derive(Debug, Clone)]
pub struct Mirror<'text> {
    url: &'text str,
    reference: String,
}

impl<'text> Mirror<'text> {
    /// The branch `branch` of the mirror at `url`.
    #[must_use]
    pub fn new(url: &'text str, branch: &str) -> Self {
        Self {
            url,
            reference: format!("refs/heads/{branch}"),
        }
    }

    /// List its branches.
    #[must_use]
    pub fn heads(&self) -> [&str; 4] {
        ["ls-remote", "-q", "--heads", self.url]
    }

    /// Fetch the branch to provision from.
    #[must_use]
    pub fn fetch_only(&self) -> [&str; 7] {
        [
            "fetch",
            "-q",
            "--depth",
            "1",
            "--no-tags",
            self.url,
            &self.reference,
        ]
    }

    /// Fetch the branch as the parent of a commit.
    #[must_use]
    pub fn fetch_parent(&self) -> [&str; 6] {
        ["fetch", "-q", "--depth", "1", self.url, &self.reference]
    }

    /// A file of the fetched branch, as `git show` names it.
    #[must_use]
    pub fn fetched(path: &str) -> String {
        format!("FETCH_HEAD:{path}")
    }

    /// Commit `tree` under a message of a subject and a body, on top of the
    /// fetched branch when there is one.
    #[must_use]
    pub fn commit<'word>(
        tree: &'word str,
        on_parent: bool,
        [subject, body]: [&'word str; 2],
    ) -> Vec<&'word str> {
        let mut args = Vec::from(["commit-tree", tree]);
        if on_parent {
            args.extend(["-p", "FETCH_HEAD"]);
        }
        args.extend(["-m", subject, "-m", body]);
        args
    }

    /// Push `commit` to the branch: never forced, so two boxes recording
    /// themselves at once refute each other by fast-forward.
    #[must_use]
    pub fn push(&self, commit: &str) -> [String; 4] {
        [
            "push".to_string(),
            "-q".to_string(),
            self.url.to_string(),
            format!("{commit}:{}", self.reference),
        ]
    }
}

#[cfg(test)]
mod tests;
