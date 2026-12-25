//! The branches and the history of a repository, as the pages get them.

use crate::git::Commit;
use alloc::vec::Vec;
use serde_json::{json, Value};

/// One commit of the history.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommitRow<'a> {
    pub sha: &'a str,
    pub author_name: &'a str,
    pub author_email: &'a str,
    pub date: &'a str,
    pub subject: &'a str,
    pub body: &'a str,
}

impl<'a> From<&'a Commit> for CommitRow<'a> {
    fn from(commit: &'a Commit) -> CommitRow<'a> {
        CommitRow {
            sha: &commit.sha,
            author_name: &commit.author_name,
            author_email: &commit.author_email,
            date: &commit.date,
            subject: &commit.subject,
            body: &commit.body,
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BranchRow<'a> {
    pub name: &'a str,
    pub default: bool,
    pub sha: &'a str,
    pub last: Option<CommitRow<'a>>,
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
mod tests {
    use super::*;

    #[test]
    fn a_page_of_history_is_one_to_a_hundred_commits() {
        assert_eq!(CommitRow::page(None), 30);
        assert_eq!(CommitRow::page(Some(0)), 1);
        assert_eq!(CommitRow::page(Some(5000)), 100);
    }

    #[test]
    fn the_default_branch_comes_first_then_by_name() {
        let commit = CommitRow {
            sha: "abc",
            author_name: "Eva",
            author_email: "eva@box",
            date: "2026-01-01",
            subject: "Fix",
            body: "",
        };
        assert_eq!(commit.json()["author"]["email"], "eva@box");
        let rows = [("Zoo", false), ("alpha", false), ("main", true)].map(|(name, default)| {
            let last = (name != "alpha").then_some(commit);
            BranchRow {
                name,
                default,
                sha: "abc",
                last,
            }
        });
        let listed = BranchRow::listed(rows.to_vec());
        let names: Vec<_> = listed.iter().map(|row| row["name"].clone()).collect();
        assert_eq!(names, ["main", "alpha", "Zoo"]);
        assert_eq!(listed[0]["commit"]["subject"], "Fix");
        assert_eq!(listed[1]["commit"]["author"], Value::Null);
    }
}
