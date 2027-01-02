//! An issue, and the people and labels GitLab writes everywhere.

use crate::github::{Entry, Label, Person};
use crate::import::Moment;
use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub(super) struct User {
    username: String,
}

impl User {
    pub(super) fn person(user: Option<User>) -> Option<Person> {
        user.map(|user| Person::new(user.username))
    }
}

#[derive(Debug, Clone, Deserialize)]
pub(super) struct Mark {
    name: String,
    #[serde(default)]
    color: String,
    description: Option<String>,
}

impl Mark {
    /// GitLab writes the colour with its `#`.
    pub(super) fn labels(marks: Vec<Mark>) -> Vec<Label> {
        let label = |mark: Mark| {
            let color = mark.color.trim_start_matches('#').to_owned();
            Label::new(mark.name, color, mark.description)
        };
        marks.into_iter().map(label).collect()
    }
}

#[derive(Debug, Clone, Deserialize, losos_fields::Fields)]
#[fields(get(iid, confidential, user_notes_count))]
pub struct Issue {
    iid: i64,
    title: String,
    description: Option<String>,
    state: String,
    author: Option<User>,
    #[serde(default)]
    labels: Vec<Mark>,
    /// Only members of the project may see it.
    #[serde(default)]
    confidential: bool,
    #[serde(default)]
    user_notes_count: i64,
    #[serde(deserialize_with = "Moment::read")]
    created_at: String,
    #[serde(deserialize_with = "Moment::read")]
    updated_at: String,
    #[serde(default, deserialize_with = "Moment::read_any")]
    closed_at: Option<String>,
}

impl Issue {
    #[must_use]
    pub fn entry(self) -> Entry {
        // Old ones were closed without a date.
        let closed = (self.state == "closed")
            .then(|| self.closed_at.unwrap_or_else(|| self.updated_at.clone()));
        Entry::build()
            .number(self.iid)
            .title(self.title)
            .body(self.description)
            .user(User::person(self.author))
            .labels(Mark::labels(self.labels))
            .created_at(self.created_at)
            .updated_at(self.updated_at)
            .closed_at(closed)
            .pull_request(None)
            .done()
    }
}

#[cfg(test)]
mod tests;
