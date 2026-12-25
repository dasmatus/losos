//! An issue or a pull request, and what hangs on it.

use alloc::string::String;
use alloc::vec::Vec;
use serde::Serialize;

/// An issue, or a pull request (`is_pull`), of one repository.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Issue {
    pub id: i64,
    pub repo_id: i64,
    pub number: i64,
    /// The account that opened it, or the name it had when that account is
    /// gone.
    pub poster: String,
    pub title: String,
    pub body: String,
    pub closed: bool,
    pub is_pull: bool,
    pub head_branch: Option<String>,
    pub base_branch: Option<String>,
    pub merged: bool,
    pub merge_commit: Option<String>,
    pub created: String,
    pub updated: String,
    pub closed_at: Option<String>,
    /// A pull request's head when it was merged or closed; while it is
    /// open, the branch says.
    pub head_sha: Option<String>,
    /// And its base then, so the diff of a finished pull request stays the
    /// one it had.
    pub base_sha: Option<String>,
    pub merged_by: Option<String>,
    pub merged_at: Option<String>,
    pub labels: Vec<Label>,
    pub assignees: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Comment {
    pub id: i64,
    pub poster: String,
    pub body: String,
    pub created: String,
    pub updated: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Label {
    pub id: i64,
    pub name: String,
    pub color: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Attachment {
    pub uuid: String,
    pub issue_id: i64,
    pub comment_id: Option<i64>,
    pub name: String,
    pub size: i64,
    pub created: String,
}

/// Which issues a list asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IssueFilter {
    /// `None`: open and closed.
    pub closed: Option<bool>,
    /// `None`: issues and pull requests.
    pub pulls: Option<bool>,
}

/// Typed so the API can answer 409 rather than 500.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0} already exists")]
pub struct Exists(pub String);
