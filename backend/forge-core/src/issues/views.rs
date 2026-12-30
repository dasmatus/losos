//! Issues and their comments as the API shows them.

use crate::records::{Attachment, Comment, Issue, Repo};
use alloc::format;
use alloc::vec::Vec;
use serde_json::{json, Value};

pub struct IssueViews;

impl IssueViews {
    /// An issue or a pull request of `repo`; `base` is where the pages
    /// start (`/repos`).
    #[must_use]
    pub fn issue(base: &str, repo: &Repo, issue: &Issue, attachments: &[Attachment]) -> Value {
        let kind = if issue.is_pull() { "pulls" } else { "issues" };
        let mut doc = json!({
            "number": issue.number(),
            "title": issue.title(),
            "body": issue.body(),
            "user": { "login": issue.poster() },
            "state": if issue.closed() { "closed" } else { "open" },
            "labels": issue.labels(),
            "assignees": issue
                .assignees()
                .iter()
                .map(|login| json!({ "login": login }))
                .collect::<Vec<_>>(),
            "created_at": issue.created(),
            "updated_at": issue.updated(),
            "closed_at": issue.closed_at(),
            "html_url": format!("{base}/{}/{}/{kind}/{}", repo.owner(), repo.name(), issue.number()),
            "assets": attachments
                .iter()
                .map(|file| Self::attachment(base, file))
                .collect::<Vec<_>>(),
        });
        if issue.is_pull() {
            doc["pull_request"] = json!({
                "head": issue.head_branch(),
                "base": issue.base_branch(),
                "merged": issue.merged(),
                "draft": issue.draft(),
                "merge_commit_sha": issue.merge_commit(),
            });
        }
        doc
    }

    fn attachment(base: &str, file: &Attachment) -> Value {
        json!({
            "uuid": file.uuid(),
            "name": file.name(),
            "size": file.size(),
            "created_at": file.created(),
            "browser_download_url": format!("{base}/api/v1/attachments/{}", file.uuid()),
        })
    }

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
}

#[cfg(test)]
mod tests;
