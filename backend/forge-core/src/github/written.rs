//! The line comments of a review on Forgejo, which are written down
//! differently from GitHub's.

use super::{Line, Person};
use crate::import::Moment;
use alloc::string::String;
use alloc::vec::Vec;
use serde::Deserialize;

/// One of them.
#[derive(Debug, Clone, Deserialize)]
pub struct Written {
    id: i64,
    pull_request_url: String,
    pull_request_review_id: Option<i64>,
    path: String,
    body: String,
    user: Option<Person>,
    /// The line as the pull request has it; 0 for one on the old side.
    #[serde(default)]
    position: i64,
    #[serde(default, rename = "original_position")]
    old_position: i64,
    commit_id: String,
    #[serde(deserialize_with = "Moment::read")]
    created_at: String,
}

impl Written {
    /// The comments of one pull request as GitHub would list them. Those on
    /// one line are a conversation: the later answer the first.
    #[must_use]
    pub fn lines(mut all: Vec<Written>) -> Vec<Line> {
        all.sort_by_key(|one| one.id);
        let same = |one: &Written, other: &Written| {
            (&one.path, one.position, one.old_position)
                == (&other.path, other.position, other.old_position)
        };
        let firsts: Vec<Option<i64>> = all
            .iter()
            .map(|one| all.iter().find(|other| same(one, other)))
            .zip(&all)
            .map(|(first, one)| first.map(|first| first.id).filter(|id| *id != one.id))
            .collect();
        all.into_iter()
            .zip(firsts)
            .map(|(one, first)| one.line(first))
            .collect()
    }

    fn line(self, first: Option<i64>) -> Line {
        let old = self.position == 0 && self.old_position > 0;
        Line::build()
            .id(self.id)
            .pull_request_url(self.pull_request_url)
            .pull_request_review_id(self.pull_request_review_id)
            .in_reply_to_id(first)
            .path(self.path)
            .body(self.body)
            .user(self.user)
            .side(Some(if old { "LEFT" } else { "RIGHT" }.into()))
            .was_at(Some(self.position.max(self.old_position).max(1)))
            .original_commit_id(self.commit_id)
            .created_at(self.created_at)
            .done()
    }
}

#[cfg(test)]
mod tests;
