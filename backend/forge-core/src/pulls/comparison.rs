//! What a pull request from one branch into another would hold.

use super::Views;
use crate::git::{Commit, FileDiff};
use alloc::string::String;
use alloc::vec::Vec;
use serde_json::{json, Value};

/// `base...head`, for the page that opens one.
#[derive(Debug, Clone)]
pub struct Comparison {
    /// Each branch with the commit it is at.
    pub base: (String, String),
    pub head: (String, String),
    pub merge_base: Option<String>,
    pub ahead: i64,
    pub behind: i64,
    pub mergeable: bool,
    /// Oldest first.
    pub commits: Vec<Commit>,
    pub files: Vec<FileDiff>,
}

impl Comparison {
    #[must_use]
    pub fn json(&self) -> Value {
        json!({
            "base": { "ref": self.base.0, "sha": self.base.1 },
            "head": { "ref": self.head.0, "sha": self.head.1 },
            "merge_base": self.merge_base,
            "ahead_by": self.ahead,
            "behind_by": self.behind,
            "mergeable": self.mergeable,
            "commits": Views::commits(&self.commits),
            "files": Views::files(&self.files),
        })
    }
}
