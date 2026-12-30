//! Code review: verdicts, and comments on lines of a diff.

use alloc::string::String;
use serde::Serialize;

/// A reviewer's verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewState {
    Approved,
    ChangesRequested,
    Commented,
}

impl ReviewState {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            ReviewState::Approved => "approved",
            ReviewState::ChangesRequested => "changes_requested",
            ReviewState::Commented => "commented",
        }
    }

    #[must_use]
    pub fn parse(word: &str) -> Option<ReviewState> {
        match word {
            "approved" => Some(ReviewState::Approved),
            "changes_requested" => Some(ReviewState::ChangesRequested),
            "commented" => Some(ReviewState::Commented),
            _ => None,
        }
    }
}

/// Which side of a diff a line comment is on: the line as it was (`old`)
/// or as the pull request has it (`new`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    Old,
    New,
}

impl Side {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Side::Old => "old",
            Side::New => "new",
        }
    }

    #[must_use]
    pub fn parse(word: &str) -> Option<Side> {
        match word {
            "old" => Some(Side::Old),
            "new" => Some(Side::New),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(
    get(id, reviewer, body, commit_id, created),
    copy(state),
    edit(state),
    build
)]
pub struct Review {
    id: i64,
    issue_id: i64,
    reviewer: String,
    state: ReviewState,
    body: String,
    commit_id: String,
    created: String,
}

/// A comment on one line of a pull request's diff.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(
    get(
        id,
        issue_id,
        review_id,
        reply_to,
        poster,
        path,
        line,
        commit_id,
        body,
        resolved,
        resolved_by,
        created,
        edited
    ),
    copy(side),
    set(poster),
    build
)]
pub struct LineComment {
    id: i64,
    issue_id: i64,
    review_id: Option<i64>,
    /// The comment this one answers; the first of a thread answers none.
    reply_to: Option<i64>,
    poster: String,
    path: String,
    line: i64,
    side: Side,
    commit_id: String,
    body: String,
    resolved: bool,
    resolved_by: Option<String>,
    created: String,
    /// When its words were last changed, if they were.
    edited: Option<String>,
}

/// A line comment as a review sends it.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(path, line, body), copy(side), build)]
pub struct NewLineComment {
    path: String,
    line: i64,
    side: Side,
    body: String,
}
