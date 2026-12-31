//! One commit with its changes, as its page reads it.

use crate::git::{Commit, FileDiff};
use crate::paths::CommitRow;
use crate::pulls::Views;
use alloc::string::String;
use alloc::vec::Vec;
use serde_json::{json, Value};

/// How far a branch that holds the commit has moved on from it.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(new)]
pub struct BranchSince {
    name: String,
    /// The commit the branch is at.
    head: String,
    /// How many commits the branch has after this one.
    ahead: i64,
}

impl BranchSince {
    fn json(&self) -> Value {
        json!({ "name": self.name, "sha": self.head, "ahead_by": self.ahead })
    }
}

/// A commit, its parents, the files it changes against the first of them,
/// and the branch it was opened from, when that branch holds it.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(build)]
pub struct CommitPage {
    commit: Commit,
    parents: Vec<String>,
    files: Vec<FileDiff>,
    branch: Option<BranchSince>,
}

impl CommitPage {
    #[must_use]
    pub fn json(&self) -> Value {
        let mut page = CommitRow::from(&self.commit).json();
        page["parents"] = json!(self.parents);
        page["files"] = json!(Views::files(&self.files));
        page["branch"] = json!(self.branch.as_ref().map(BranchSince::json));
        page
    }
}
