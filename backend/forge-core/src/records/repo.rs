//! A repository, and what a person may do in it.

use super::Visibility;
use alloc::string::String;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Repo {
    pub id: i64,
    pub owner_id: i64,
    pub owner: String,
    pub name: String,
    pub description: String,
    /// Not public: what the API and the events call private.
    pub private: bool,
    pub visibility: Visibility,
    pub default_branch: String,
    pub fork_of: Option<i64>,
    pub created: String,
    pub updated: String,
    /// The repository's chat room, when its owner asked for one.
    pub chat_room: Option<String>,
}

/// What a person may do in one repository, weakest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Permission {
    None,
    Read,
    Write,
    Admin,
}

impl Permission {
    #[must_use]
    pub fn parse(word: &str) -> Option<Permission> {
        match word {
            "read" => Some(Permission::Read),
            "write" => Some(Permission::Write),
            "admin" => Some(Permission::Admin),
            _ => None,
        }
    }

    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Permission::None => "none",
            Permission::Read => "read",
            Permission::Write => "write",
            Permission::Admin => "admin",
        }
    }
}

/// One checkout of a repository on someone's computer, as its pushes name it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Worktree {
    pub id: i64,
    pub repo_id: i64,
    pub owner: String,
    pub computer: String,
    pub name: String,
    pub branch: String,
    pub head: String,
    pub updated: String,
}
