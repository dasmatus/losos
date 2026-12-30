//! A pull request as GitHub lists it.

use super::{Label, Person};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use serde::Deserialize;

/// One side: a branch, the commit it was at and whose it is.
#[derive(Debug, Clone, Deserialize)]
struct Side {
    #[serde(rename = "ref")]
    branch: String,
    sha: String,
    /// Null once a fork is deleted.
    repo: Option<Home>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct Home {
    id: i64,
}

#[derive(Debug, Clone, Deserialize, losos_fields::Fields)]
#[fields(get(
    number, title, labels, draft, created_at, updated_at, closed_at, merged_at
))]
pub struct Pull {
    number: i64,
    title: String,
    body: Option<String>,
    user: Option<Person>,
    #[serde(default)]
    labels: Vec<Label>,
    #[serde(default)]
    draft: bool,
    state: String,
    created_at: String,
    updated_at: String,
    closed_at: Option<String>,
    merged_at: Option<String>,
    merge_commit_sha: Option<String>,
    head: Side,
    base: Side,
}

impl Pull {
    #[must_use]
    pub fn body(&self) -> &str {
        self.body.as_deref().unwrap_or("")
    }

    #[must_use]
    pub fn author(&self) -> String {
        Person::name(self.user.as_ref())
    }

    #[must_use]
    pub fn is_open(&self) -> bool {
        self.state == "open"
    }

    #[must_use]
    pub fn is_merged(&self) -> bool {
        self.merged_at.is_some()
    }

    /// The commit it was merged as, once it was.
    #[must_use]
    pub fn merge_commit(&self) -> Option<&str> {
        self.merge_commit_sha
            .as_deref()
            .filter(|_| self.is_merged())
    }

    #[must_use]
    pub fn head(&self) -> &str {
        &self.head.sha
    }

    #[must_use]
    pub fn base(&self) -> &str {
        &self.base.sha
    }

    #[must_use]
    pub fn base_branch(&self) -> &str {
        &self.base.branch
    }

    /// Whether its commits are on a branch of a fork, which the import does
    /// not bring over.
    #[must_use]
    pub fn is_from_a_fork(&self) -> bool {
        self.head.repo != self.base.repo
    }

    /// The branch it is on here: its own, or `pull/12` for one from a fork.
    #[must_use]
    pub fn branch(&self) -> String {
        if self.is_from_a_fork() {
            format!("pull/{}", self.number)
        } else {
            self.head.branch.clone()
        }
    }
}

#[cfg(test)]
mod tests;
