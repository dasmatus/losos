//! Where a pull request stands between its two branches.

use crate::git::MergeTree;
use crate::records::Issue;
use alloc::string::String;
use alloc::vec::Vec;

/// The commits a pull request is between, now (open) or when it ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ends {
    /// `None` when the head branch is gone.
    pub head: Option<String>,
    /// `None` when the base branch is gone.
    pub base: Option<String>,
}

impl Ends {
    /// Those on record for a pull request that ended; `None` while it is
    /// open, when its branches say.
    #[must_use]
    pub fn kept(pull: &Issue) -> Option<Ends> {
        pull.closed.then(|| Ends {
            head: pull.head_sha.clone(),
            base: pull.base_sha.clone(),
        })
    }

    /// (head, base), when both are there.
    #[must_use]
    pub fn both(&self) -> Option<(&str, &str)> {
        Some((self.head.as_deref()?, self.base.as_deref()?))
    }
}

/// What the page shows about a pull request beside its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Standing {
    pub ends: Ends,
    pub merge_base: Option<String>,
    pub ahead: i64,
    pub behind: i64,
    /// `None` while it cannot be told (a branch is gone, or it is closed).
    pub mergeable: Option<bool>,
    pub conflicts: Vec<String>,
    /// The head already contains the base: a fast-forward is possible.
    pub fast_forward: bool,
}

impl Standing {
    /// Before anything but the ends is known.
    #[must_use]
    pub fn at(ends: Ends) -> Standing {
        Standing {
            ends,
            merge_base: None,
            ahead: 0,
            behind: 0,
            mergeable: None,
            conflicts: Vec::new(),
            fast_forward: false,
        }
    }

    /// Whether an open pull request can merge, by the merge git tried:
    /// `None` when the two histories have nothing in common.
    pub fn settle(&mut self, tried: Option<MergeTree>) {
        self.mergeable = Some(Self::merges(tried.as_ref()));
        self.conflicts = tried.map(|merge| merge.conflicts).unwrap_or_default();
    }

    /// Whether a tried merge went through.
    #[must_use]
    pub fn merges(tried: Option<&MergeTree>) -> bool {
        tried.is_some_and(|merge| merge.conflicts.is_empty())
    }
}
