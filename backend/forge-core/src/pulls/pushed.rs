//! What a push means for the open pull requests.

use super::Ends;
use crate::records::Issue;
use alloc::string::String;

/// How the refs moved, as `(name, old, new)`.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(names(value), new)]
pub struct Pushed<'a>(&'a [(String, String, String)]);

impl Pushed<'_> {
    /// Whether the push moved `branch`.
    #[must_use]
    pub fn moved(&self, branch: &str) -> bool {
        self.0
            .iter()
            .any(|(name, _, _)| name.strip_prefix("refs/heads/") == Some(branch))
    }

    /// Whether the push moved either of the pull request's branches.
    #[must_use]
    pub fn touches(&self, pull: &Issue) -> bool {
        match (pull.head_branch().as_deref(), pull.base_branch().as_deref()) {
            (Some(head), Some(base)) => self.moved(head) || self.moved(base),
            _ => false,
        }
    }

    /// The (head, base) of a pull request the push may have merged: its
    /// base moved, and it did if the base contains the head now.
    #[must_use]
    pub fn may_have_merged<'e>(&self, pull: &Issue, ends: &'e Ends) -> Option<(&'e str, &'e str)> {
        let base_moved = pull.base_branch().as_deref().is_some_and(|b| self.moved(b));
        ends.both()
            .filter(|(head, base)| base_moved && head != base)
    }

    /// Whether the pull request has new commits.
    #[must_use]
    pub fn synchronises(&self, pull: &Issue) -> bool {
        pull.head_branch().as_deref().is_some_and(|b| self.moved(b))
    }
}
