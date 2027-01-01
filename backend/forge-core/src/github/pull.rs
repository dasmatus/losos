//! A pull request as GitHub lists it.

use super::{Label, Person};
use crate::import::Moment;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use serde::Deserialize;

/// One side: a branch, the commit it was at and whose it is.
#[derive(Debug, Clone, Deserialize, losos_fields::Fields)]
#[fields(build)]
pub struct Tip {
    #[serde(rename = "ref")]
    branch: String,
    sha: String,
    /// Null once a fork is deleted.
    repo: Option<Home>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, losos_fields::Fields)]
#[fields(new)]
pub struct Home {
    id: i64,
}

#[derive(Debug, Clone, Deserialize, losos_fields::Fields)]
#[fields(
    get(
        number,
        title,
        labels,
        draft,
        created_at,
        updated_at,
        closed_at,
        merged_at,
        review_comments
    ),
    build
)]
pub struct Pull {
    number: i64,
    title: String,
    body: Option<String>,
    user: Option<Person>,
    #[serde(default)]
    labels: Vec<Label>,
    #[serde(default)]
    draft: bool,
    /// `open` or `closed`.
    state: String,
    #[serde(deserialize_with = "Moment::read")]
    created_at: String,
    #[serde(deserialize_with = "Moment::read")]
    updated_at: String,
    #[serde(default, deserialize_with = "Moment::read_any")]
    closed_at: Option<String>,
    #[serde(default, deserialize_with = "Moment::read_any")]
    merged_at: Option<String>,
    merge_commit_sha: Option<String>,
    head: Tip,
    base: Tip,
    /// Where the changes start, which only Forgejo says.
    merge_base: Option<String>,
    /// How many comments stand on its lines, which only Forgejo says.
    #[serde(default)]
    review_comments: i64,
}

impl Pull {
    #[must_use]
    pub fn body(&self) -> &str {
        self.body.as_deref().unwrap_or("")
    }

    #[must_use]
    pub fn author(&self) -> &str {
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
        self.merge_base.as_deref().unwrap_or(&self.base.sha)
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
    /// Forgejo names a hidden ref once the branch is deleted.
    #[must_use]
    pub fn branch(&self) -> String {
        if self.is_from_a_fork() || self.head.branch.starts_with("refs/") {
            format!("pull/{}", self.number)
        } else {
            self.head.branch.clone()
        }
    }
}

#[cfg(test)]
mod tests;
