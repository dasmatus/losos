//! The branches and the history of a repository, as the pages get them.

use crate::git::Commit;
use alloc::vec::Vec;
use serde_json::{json, Value};

/// One commit of the history.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommitRow<'a> {
    sha: &'a str,
    author_name: &'a str,
    author_email: &'a str,
    date: &'a str,
    subject: &'a str,
    body: &'a str,
}

impl<'a> From<&'a Commit> for CommitRow<'a> {
    fn from(commit: &'a Commit) -> CommitRow<'a> {
        CommitRow {
            sha: commit.sha(),
            author_name: commit.author_name(),
            author_email: commit.author_email(),
            date: commit.date(),
            subject: commit.subject(),
            body: commit.body(),
        }
    }
}

impl CommitRow<'_> {
    /// How many commits a page of history lists, for what was asked.
    #[must_use]
    pub fn page(asked: Option<usize>) -> usize {
        asked.unwrap_or(30).clamp(1, 100)
    }

    #[must_use]
    pub fn json(&self) -> Value {
        json!({
            "sha": self.sha,
            "author": { "name": self.author_name, "email": self.author_email },
            "date": self.date,
            "subject": self.subject,
            "body": self.body,
        })
    }
}

/// One branch, and the commit it is on when git could read it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(build)]
pub struct BranchRow<'a> {
    name: &'a str,
    default: bool,
    sha: &'a str,
    last: Option<CommitRow<'a>>,
}

impl BranchRow<'_> {
    fn json(&self) -> Value {
        json!({
            "name": self.name,
            "default": self.default,
            "commit": {
                "sha": self.sha,
                "subject": self.last.map(|commit| commit.subject),
                "date": self.last.map(|commit| commit.date),
                "author": self.last.map(|commit| commit.author_name),
            },
        })
    }

    /// The list a page shows: the default branch first, then by name
    /// whatever its case.
    #[must_use]
    pub fn listed(mut rows: Vec<BranchRow<'_>>) -> Vec<Value> {
        rows.sort_by_cached_key(|row| (!row.default, row.name.to_lowercase()));
        rows.iter().map(BranchRow::json).collect()
    }
}

#[cfg(test)]
mod tests;
