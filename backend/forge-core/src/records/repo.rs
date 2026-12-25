//! A repository, and what a person may do in it.

use super::Visibility;
use alloc::string::String;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(
    get(
        id,
        owner_id,
        owner,
        name,
        description,
        private,
        default_branch,
        fork_of,
        created,
        updated,
        chat_room
    ),
    copy(visibility),
    set(description),
    with(id, visibility, updated),
    build
)]
pub struct Repo {
    id: i64,
    owner_id: i64,
    owner: String,
    name: String,
    description: String,
    /// Not public: what the API and the events call private.
    private: bool,
    visibility: Visibility,
    default_branch: String,
    fork_of: Option<i64>,
    created: String,
    updated: String,
    /// The repository's chat room, when its owner asked for one.
    chat_room: Option<String>,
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
#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get(id, owner, computer, name, branch, head, updated), build)]
pub struct Worktree {
    id: i64,
    repo_id: i64,
    owner: String,
    computer: String,
    name: String,
    branch: String,
    head: String,
    updated: String,
}
