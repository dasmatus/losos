//! Commits, files, reviews and comments as the pages read them.

use crate::git::{Commit, FileDiff};
use crate::records::{Comment, LineComment, Review, Worktree};
use alloc::vec::Vec;
use serde_json::{json, Value};

/// The shapes, given the box's one bot account: LosOS Reviewer. Its reviews
/// and comments carry its name and the mark the pages draw beside it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(new)]
pub struct Views<'a> {
    bot_login: &'a str,
    bot_name: &'a str,
}

impl Views<'_> {
    /// The author of a review or a line comment.
    fn author(&self, login: &str) -> Value {
        if login == self.bot_login {
            json!({ "login": login, "is_bot": true, "full_name": self.bot_name })
        } else {
            json!({ "login": login, "is_bot": false })
        }
    }

    #[must_use]
    pub fn review(&self, review: &Review) -> Value {
        json!({
            "id": review.id(),
            "user": self.author(review.reviewer()),
            "state": review.state(),
            "body": review.body(),
            "commit_id": review.commit_id(),
            "submitted_at": review.created(),
        })
    }

    #[must_use]
    pub fn line_comment(&self, comment: &LineComment) -> Value {
        json!({
            "id": comment.id(),
            "review_id": comment.review_id(),
            "in_reply_to": comment.reply_to(),
            "user": self.author(comment.poster()),
            "path": comment.path(),
            "line": comment.line(),
            "side": comment.side(),
            "commit_id": comment.commit_id(),
            "body": comment.body(),
            "resolved": comment.resolved(),
            "resolved_by": comment.resolved_by().as_ref().map(|login| json!({ "login": login })),
            "created_at": comment.created(),
            "edited_at": comment.edited(),
        })
    }

    /// A comment on the conversation.
    #[must_use]
    pub fn comment(comment: &Comment) -> Value {
        json!({
            "id": comment.id(),
            "user": { "login": comment.poster() },
            "body": comment.body(),
            "created_at": comment.created(),
            "updated_at": comment.updated(),
            "edited_at": comment.edited(),
        })
    }

    fn commit(commit: &Commit) -> Value {
        json!({
            "sha": commit.sha(),
            "author": { "name": commit.author_name(), "email": commit.author_email() },
            "date": commit.date(),
            "subject": commit.subject(),
            "body": commit.body(),
        })
    }

    #[must_use]
    pub fn commits(commits: &[Commit]) -> Vec<Value> {
        commits.iter().map(Self::commit).collect()
    }

    fn file(file: &FileDiff) -> Value {
        json!({
            "filename": file.path(),
            "previous_filename": file.old_path(),
            "status": file.status(),
            "additions": file.additions(),
            "deletions": file.deletions(),
            "binary": file.binary(),
            "patch": file.patch(),
            "too_large": file.too_large(),
            "content_changed": !file.same_content(),
            "mode_change": file.mode_change(),
        })
    }

    #[must_use]
    pub fn files(files: &[FileDiff]) -> Vec<Value> {
        files.iter().map(Self::file).collect()
    }

    /// The checkout that pushes `branch`, or null.
    #[must_use]
    pub fn worktree(worktrees: &[Worktree], branch: Option<&str>) -> Value {
        worktrees
            .iter()
            .find(|tree| Some(tree.branch().as_str()) == branch)
            .map_or(Value::Null, |tree| {
                json!({
                    "id": tree.id(),
                    "owner": { "login": tree.owner() },
                    "computer": tree.computer(),
                    "name": tree.name(),
                    "head": tree.head(),
                    "updated_at": tree.updated(),
                })
            })
    }
}
