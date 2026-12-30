//! An issue or a pull request, and what hangs on it.

use alloc::string::String;
use alloc::vec::Vec;
use serde::Serialize;

/// An issue, or a pull request (`is_pull`), of one repository.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(
    get,
    set(closed, is_pull, merged, labels, assignees),
    with(number, closed, head_branch, base_branch, head_sha, base_sha),
    build
)]
pub struct Issue {
    id: i64,
    repo_id: i64,
    number: i64,
    /// The account that opened it, or the name it had when that account is
    /// gone.
    poster: String,
    title: String,
    body: String,
    closed: bool,
    is_pull: bool,
    head_branch: Option<String>,
    base_branch: Option<String>,
    merged: bool,
    merge_commit: Option<String>,
    created: String,
    updated: String,
    closed_at: Option<String>,
    /// A pull request's head when it was merged or closed; while it is
    /// open, the branch says.
    head_sha: Option<String>,
    /// And its base then, so the diff of a finished pull request stays the
    /// one it had.
    base_sha: Option<String>,
    merged_by: Option<String>,
    merged_at: Option<String>,
    labels: Vec<Label>,
    assignees: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get, build)]
pub struct Comment {
    id: i64,
    poster: String,
    body: String,
    created: String,
    updated: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get, build)]
pub struct Label {
    id: i64,
    name: String,
    color: String,
    description: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get(uuid, name, size, created), edit(name), build)]
pub struct Attachment {
    uuid: String,
    issue_id: i64,
    comment_id: Option<i64>,
    name: String,
    size: i64,
    created: String,
}

/// A file sent with the issues of a project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get, build)]
pub struct ProjectFile {
    uuid: String,
    #[serde(skip)]
    project_id: i64,
    name: String,
    size: i64,
}

/// Which issues a list asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, new)]
pub struct IssueFilter {
    /// `None`: open and closed.
    closed: Option<bool>,
    /// `None`: issues and pull requests.
    pulls: Option<bool>,
}

/// Typed so the API can answer 409 rather than 500.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, losos_fields::Fields)]
#[fields(names(value), get, new)]
#[error("{0} already exists")]
pub struct Exists(String);
