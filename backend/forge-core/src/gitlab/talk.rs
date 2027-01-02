//! What people wrote on an issue or a merge request.

use super::issue::User;
use crate::github::{Line, Said};
use crate::import::Moment;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde::Deserialize;

/// One comment.
#[derive(Debug, Clone, Deserialize)]
pub struct Note {
    id: i64,
    #[serde(default)]
    body: String,
    author: Option<User>,
    /// GitLab wrote it, about a change of a label and the like.
    #[serde(default)]
    system: bool,
    /// Only members of the project may see it.
    #[serde(default)]
    internal: bool,
    /// The older name of `internal`.
    #[serde(default)]
    confidential: Option<bool>,
    position: Option<Place>,
    #[serde(deserialize_with = "Moment::read")]
    created_at: String,
    #[serde(deserialize_with = "Moment::read")]
    updated_at: String,
}

/// The line a comment stands on.
#[derive(Debug, Clone, Deserialize)]
struct Place {
    head_sha: Option<String>,
    old_path: Option<String>,
    new_path: Option<String>,
    old_line: Option<i64>,
    new_line: Option<i64>,
}

impl Note {
    /// Whether everybody who sees the project was meant to read it.
    #[must_use]
    pub fn is_for_all(&self) -> bool {
        !self.system && !self.internal && self.confidential != Some(true)
    }

    /// As a comment on `number`, its number here.
    #[must_use]
    pub fn said(self, number: i64) -> Said {
        Said::build()
            .issue_url(number.to_string())
            .pull_request_url(String::new())
            .body(Some(self.body))
            .user(User::person(self.author))
            .created_at(self.created_at)
            .updated_at(self.updated_at)
            .done()
    }

    /// As a comment on a line of pull request `number`.
    fn line(self, number: i64, first: Option<i64>, place: &Place) -> Line {
        let old = place.new_line.is_none() && place.old_line.is_some();
        let (path, line) = if old {
            (&place.old_path, place.old_line)
        } else {
            (&place.new_path, place.new_line)
        };
        Line::build()
            .id(self.id)
            .pull_request_url(format!("/{number}"))
            .pull_request_review_id(None)
            .in_reply_to_id(first)
            .path(path.clone().unwrap_or_default())
            .body(self.body)
            .user(User::person(self.author))
            .side(Some(if old { "LEFT" } else { "RIGHT" }.into()))
            .was_at(line)
            .original_commit_id(place.head_sha.clone().unwrap_or_default())
            .created_at(self.created_at)
            .done()
    }
}

/// A comment and the answers to it.
#[derive(Debug, Clone, Deserialize)]
pub struct Discussion {
    notes: Vec<Note>,
}

impl Discussion {
    /// What was said on pull request `number`, and on lines of its changes.
    #[must_use]
    pub fn split(discussions: Vec<Discussion>, number: i64) -> (Vec<Said>, Vec<Line>) {
        let (mut said, mut lines) = (Vec::new(), Vec::new());
        for discussion in discussions {
            let notes = discussion.notes.into_iter().filter(Note::is_for_all);
            let mut first: Option<(i64, Place)> = None;
            for note in notes {
                match (&first, note.position.clone()) {
                    (Some((id, place)), _) => {
                        let id = *id;
                        lines.push(note.line(number, Some(id), place));
                    }
                    (None, Some(place)) => {
                        first = Some((note.id, place.clone()));
                        lines.push(note.line(number, None, &place));
                    }
                    (None, None) => said.push(note.said(number)),
                }
            }
        }
        (said, lines)
    }
}

#[cfg(test)]
mod tests;
