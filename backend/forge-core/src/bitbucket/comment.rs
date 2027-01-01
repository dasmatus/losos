//! A comment on a pull request, or on a line of its changes.

use super::request::User;
use crate::github::{Line, Said};
use crate::import::Moment;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Comment {
    id: i64,
    content: Content,
    user: Option<User>,
    #[serde(default)]
    deleted: bool,
    /// Written, but not sent yet.
    #[serde(default)]
    pending: bool,
    inline: Option<Place>,
    parent: Option<Parent>,
    #[serde(deserialize_with = "Moment::read")]
    created_on: String,
    #[serde(deserialize_with = "Moment::read")]
    updated_on: String,
}

#[derive(Debug, Clone, Deserialize)]
struct Content {
    #[serde(default)]
    raw: String,
}

#[derive(Debug, Clone, Deserialize)]
struct Parent {
    id: i64,
}

#[derive(Debug, Clone, Deserialize)]
struct Place {
    path: String,
    /// The line before the change.
    from: Option<i64>,
    /// The line after it.
    to: Option<i64>,
}

impl Comment {
    /// What was said on pull request `number`, and on lines of its changes,
    /// whose newest commit is `commit`. An answer goes to the comment that
    /// started the conversation.
    #[must_use]
    pub fn split(mut all: Vec<Comment>, number: i64, commit: &str) -> (Vec<Said>, Vec<Line>) {
        all.sort_by_key(|one| one.id);
        let (mut said, mut lines) = (Vec::new(), Vec::new());
        let mut firsts: BTreeMap<i64, (i64, Place)> = BTreeMap::new();
        for one in all {
            if one.deleted || one.pending {
                continue;
            }
            let answers = one
                .parent
                .as_ref()
                .and_then(|parent| firsts.get(&parent.id).cloned());
            let id = one.id;
            match (answers, one.inline.clone()) {
                (Some((first, place)), _) => {
                    lines.push(one.line(number, commit, Some(first), &place));
                    firsts.insert(id, (first, place));
                }
                (None, Some(place)) => {
                    lines.push(one.line(number, commit, None, &place));
                    firsts.insert(id, (id, place));
                }
                (None, None) => said.push(one.said(number)),
            }
        }
        (said, lines)
    }

    fn said(self, number: i64) -> Said {
        Said::build()
            .issue_url(number.to_string())
            .pull_request_url(String::new())
            .body(Some(self.content.raw))
            .user(User::person(self.user))
            .created_at(self.created_on)
            .updated_at(self.updated_on)
            .done()
    }

    fn line(self, number: i64, commit: &str, first: Option<i64>, place: &Place) -> Line {
        let old = place.to.is_none() && place.from.is_some();
        Line::build()
            .id(self.id)
            .pull_request_url(format!("/{number}"))
            .pull_request_review_id(None)
            .in_reply_to_id(first)
            .path(place.path.clone())
            .body(self.content.raw)
            .user(User::person(self.user))
            .side(Some(if old { "LEFT" } else { "RIGHT" }.into()))
            .was_at(place.to.or(place.from))
            .original_commit_id(commit.into())
            .created_at(self.created_on)
            .done()
    }
}

#[cfg(test)]
mod tests;
