//! What a pull request from one branch into another would hold.

use super::Views;
use crate::git::{Commit, FileDiff};
use alloc::string::String;
use alloc::vec::Vec;
use serde_json::{json, Value};

/// `base...head`, for the page that opens one.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(build)]
pub struct Comparison {
    /// Each branch with the commit it is at.
    base: (String, String),
    head: (String, String),
    merge_base: Option<String>,
    ahead: i64,
    behind: i64,
    mergeable: bool,
    /// Oldest first.
    commits: Vec<Commit>,
    files: Vec<FileDiff>,
    /// What the base branch wants a description to start as.
    template: Option<String>,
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
            "template": self.template,
        })
    }
}
