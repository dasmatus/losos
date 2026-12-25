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

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Review {
    pub id: i64,
    pub issue_id: i64,
    pub reviewer: String,
    pub state: ReviewState,
    pub body: String,
    pub commit_id: String,
    pub created: String,
}

/// A comment on one line of a pull request's diff.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LineComment {
    pub id: i64,
    pub issue_id: i64,
    pub review_id: Option<i64>,
    /// The comment this one answers; the first of a thread answers none.
    pub reply_to: Option<i64>,
    pub poster: String,
    pub path: String,
    pub line: i64,
    pub side: Side,
    pub commit_id: String,
    pub body: String,
    pub resolved: bool,
    pub resolved_by: Option<String>,
    pub created: String,
}

/// A line comment as a review sends it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewLineComment {
    pub path: String,
    pub line: i64,
    pub side: Side,
    pub body: String,
}
