//! A pull request as its page reads it.

use super::Standing;
use crate::records::{Issue, Permission};
use alloc::vec::Vec;
use serde_json::{json, Value};

/// What the page shows beside what any issue has.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(build)]
pub struct PullPage<'a> {
    pull: &'a Issue,
    standing: Standing,
    /// The reviewers and the worktree, in their own shapes.
    reviewers: Value,
    worktree: Value,
    /// Who has it merge by itself, or null.
    auto_merge: Value,
    /// The issues it finishes.
    closes: Vec<Value>,
    comments: usize,
    review_comments: usize,
    changed_files: usize,
    /// What the reader may do in the repository.
    permission: Permission,
}

impl PullPage<'_> {
    /// Adds the pull request's fields to `issue`, its shape as an issue.
    #[must_use]
    pub fn json(self, issue: Value) -> Value {
        let (pull, standing) = (self.pull, self.standing);
        let mut doc = issue;
        doc["merged"] = json!(pull.merged());
        doc["merged_by"] = json!(pull
            .merged_by()
            .as_ref()
            .map(|login| json!({ "login": login })));
        doc["merged_at"] = json!(pull.merged_at());
        doc["merge_commit_sha"] = json!(pull.merge_commit());
        doc["head"] = json!({ "ref": pull.head_branch(), "sha": standing.ends().head() });
        doc["base"] = json!({ "ref": pull.base_branch(), "sha": standing.ends().base() });
        doc["merge_base"] = json!(standing.merge_base());
        doc["ahead_by"] = json!(standing.ahead());
        doc["behind_by"] = json!(standing.behind());
        doc["mergeable"] = json!(standing.mergeable());
        doc["conflicts"] = json!(standing.conflicts());
        doc["fast_forward"] = json!(standing.fast_forward());
        doc["reviewers"] = self.reviewers;
        doc["worktree"] = self.worktree;
        doc["comments"] = json!(self.comments);
        doc["review_comments"] = json!(self.review_comments);
        doc["changed_files"] = json!(self.changed_files);
        let ready = !pull.closed() && !pull.draft();
        doc["can_merge"] = json!(self.permission >= Permission::Write && ready);
        doc["permission"] = json!(self.permission);
        doc["auto_merge"] = self.auto_merge;
        doc["closes"] = Value::Array(self.closes);
        doc
    }
}
