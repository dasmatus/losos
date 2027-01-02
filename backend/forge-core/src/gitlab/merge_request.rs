//! A merge request.

use super::issue::{Mark, User};
use super::Numbers;
use crate::github::{Home, Pull, Tip};
use crate::import::Moment;
use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize, losos_fields::Fields)]
#[fields(get(iid, user_notes_count, updated_at))]
pub struct MergeRequest {
    iid: i64,
    title: String,
    description: Option<String>,
    state: String,
    author: Option<User>,
    #[serde(default)]
    labels: Vec<Mark>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    user_notes_count: i64,
    /// Null when the source branch was empty.
    sha: Option<String>,
    source_branch: String,
    target_branch: String,
    source_project_id: Option<i64>,
    target_project_id: i64,
    merge_commit_sha: Option<String>,
    squash_commit_sha: Option<String>,
    #[serde(deserialize_with = "Moment::read")]
    created_at: String,
    #[serde(deserialize_with = "Moment::read")]
    updated_at: String,
    #[serde(default, deserialize_with = "Moment::read_any")]
    merged_at: Option<String>,
    #[serde(default, deserialize_with = "Moment::read_any")]
    closed_at: Option<String>,
}

impl MergeRequest {
    #[must_use]
    pub fn is_open(&self) -> bool {
        matches!(self.state.as_str(), "opened" | "locked")
    }

    /// Whether it was merged without a commit of its own. Where its changes
    /// start is then known to GitLab alone ([`Detail`]).
    #[must_use]
    pub fn left_no_commit(&self) -> bool {
        self.state == "merged"
            && self.merge_commit_sha.is_none()
            && self.squash_commit_sha.is_none()
    }

    #[must_use]
    pub fn head(&self) -> &str {
        self.sha.as_deref().unwrap_or("")
    }

    /// The same under its number here. `start` is the commit its changes
    /// are counted from, where that had to be asked for.
    #[must_use]
    pub fn pull(self, numbers: Numbers, start: Option<String>) -> Pull {
        let (open, merged) = (self.is_open(), self.state == "merged");
        let ended = |at: Option<String>| at.unwrap_or_else(|| self.updated_at.clone());
        let merged_at = merged.then(|| ended(self.merged_at.clone()));
        let closed_at = (!open).then(|| match &merged_at {
            Some(at) => at.clone(),
            None => ended(self.closed_at.clone()),
        });
        let tip = |branch: String, sha: String, project: Option<i64>| {
            Tip::build()
                .branch(branch)
                .sha(sha)
                .repo(project.map(Home::new))
                .done()
        };
        let head = self.head().to_owned();
        Pull::build()
            .number(numbers.merge_request(self.iid))
            .title(self.title)
            .body(self.description)
            .user(User::person(self.author))
            .labels(Mark::labels(self.labels))
            .draft(self.draft)
            .state(if open { "open" } else { "closed" }.into())
            .created_at(self.created_at)
            .updated_at(self.updated_at)
            .closed_at(closed_at)
            .merged_at(merged_at)
            .merge_commit_sha(self.merge_commit_sha.or(self.squash_commit_sha))
            .head(tip(self.source_branch, head, self.source_project_id))
            .base(tip(
                self.target_branch,
                String::new(),
                Some(self.target_project_id),
            ))
            .merge_base(start)
            .review_comments(0)
            .done()
    }
}

/// What only the merge request itself says, not their list.
#[derive(Debug, Clone, Deserialize)]
pub struct Detail {
    diff_refs: Option<Ends>,
}

#[derive(Debug, Clone, Deserialize)]
struct Ends {
    base_sha: Option<String>,
}

impl Detail {
    /// The commit its changes are counted from.
    #[must_use]
    pub fn start(self) -> Option<String> {
        self.diff_refs?.base_sha
    }
}

#[cfg(test)]
mod tests;
