//! The other things GitHub lists: labels, issues, comments and lines of
//! code people wrote on.

use super::{Page, Person};
use crate::import::Moment;
use crate::records::Side;
use alloc::string::String;
use alloc::vec::Vec;
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, losos_fields::Fields)]
#[fields(get(name, color), new)]
pub struct Label {
    name: String,
    /// Six hexadecimal digits.
    #[serde(default)]
    color: String,
    description: Option<String>,
}

impl Label {
    #[must_use]
    pub fn description(&self) -> &str {
        self.description.as_deref().unwrap_or("")
    }
}

/// An issue, or a pull request in the list of issues.
#[derive(Debug, Clone, Deserialize, losos_fields::Fields)]
#[fields(get(number, title, labels, created_at, updated_at, closed_at), build)]
pub struct Entry {
    number: i64,
    title: String,
    body: Option<String>,
    user: Option<Person>,
    #[serde(default)]
    labels: Vec<Label>,
    #[serde(deserialize_with = "Moment::read")]
    created_at: String,
    #[serde(deserialize_with = "Moment::read")]
    updated_at: String,
    #[serde(default, deserialize_with = "Moment::read_any")]
    closed_at: Option<String>,
    pull_request: Option<serde::de::IgnoredAny>,
}

impl Entry {
    #[must_use]
    pub fn body(&self) -> &str {
        self.body.as_deref().unwrap_or("")
    }

    #[must_use]
    pub fn author(&self) -> &str {
        Person::name(self.user.as_ref())
    }

    #[must_use]
    pub fn is_pull(&self) -> bool {
        self.pull_request.is_some()
    }
}

/// A comment in a conversation.
#[derive(Debug, Clone, Deserialize, losos_fields::Fields)]
#[fields(get(created_at, updated_at), build)]
pub struct Said {
    #[serde(default)]
    issue_url: String,
    /// What Forgejo gives instead for one on a pull request.
    #[serde(default)]
    pull_request_url: String,
    body: Option<String>,
    user: Option<Person>,
    #[serde(deserialize_with = "Moment::read")]
    created_at: String,
    #[serde(deserialize_with = "Moment::read")]
    updated_at: String,
}

impl Said {
    /// The number of what it was said on.
    #[must_use]
    pub fn number(&self) -> Option<i64> {
        Page::number_in(&self.issue_url).or_else(|| Page::number_in(&self.pull_request_url))
    }

    #[must_use]
    pub fn body(&self) -> &str {
        self.body.as_deref().unwrap_or("")
    }

    #[must_use]
    pub fn author(&self) -> &str {
        Person::name(self.user.as_ref())
    }
}

/// A comment on a line of the changes.
#[derive(Debug, Clone, Deserialize, losos_fields::Fields)]
#[fields(
    get(id, path, body, created_at),
    copy(in_reply_to_id, pull_request_review_id),
    build
)]
pub struct Line {
    id: i64,
    pull_request_url: String,
    pull_request_review_id: Option<i64>,
    in_reply_to_id: Option<i64>,
    path: String,
    body: String,
    user: Option<Person>,
    side: Option<String>,
    #[serde(rename = "original_line")]
    was_at: Option<i64>,
    original_commit_id: String,
    #[serde(deserialize_with = "Moment::read")]
    created_at: String,
}

impl Line {
    #[must_use]
    pub fn number(&self) -> Option<i64> {
        Page::number_in(&self.pull_request_url)
    }

    #[must_use]
    pub fn author(&self) -> &str {
        Person::name(self.user.as_ref())
    }

    /// The line it was written on, of the commit it was written on. A
    /// comment on a whole file stands on its first line.
    #[must_use]
    pub fn line(&self) -> i64 {
        self.was_at.unwrap_or(1)
    }

    #[must_use]
    pub fn commit(&self) -> &str {
        &self.original_commit_id
    }

    #[must_use]
    pub fn side(&self) -> Side {
        if self.side.as_deref() == Some("LEFT") {
            Side::Old
        } else {
            Side::New
        }
    }
}

#[cfg(test)]
mod tests;
