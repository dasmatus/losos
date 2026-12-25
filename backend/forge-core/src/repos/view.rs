//! A repository as the API shows it.

use crate::records::{Permission, Repo};
use alloc::format;
use alloc::string::String;
use serde_json::{json, Value};

/// Where the caller reached the box.
#[derive(Debug, Clone, Copy)]
pub struct Origin<'a> {
    pub scheme: &'a str,
    pub host: &'a str,
    /// Where the pages start (`/repos`), with no slash at the end.
    pub base: &'a str,
}

impl Origin<'_> {
    /// The address a clone of `repo` uses.
    #[must_use]
    pub fn clone_url(&self, repo: &Repo) -> String {
        format!(
            "{}://{}{}/{}/{}.git",
            self.scheme, self.host, self.base, repo.owner, repo.name
        )
    }
}

/// A repository with what its record does not say.
#[derive(Debug, Clone)]
pub struct RepoView<'a> {
    pub repo: &'a Repo,
    /// What the caller may do there.
    pub permission: Permission,
    /// It has no branch and no tag.
    pub empty: bool,
    pub ai_review: bool,
    /// The server its chat room is joined over.
    pub chat_via: Option<String>,
    /// Where the pages start, as in [`Origin::base`].
    pub base: &'a str,
    pub clone_url: String,
}

impl RepoView<'_> {
    #[must_use]
    pub fn json(&self) -> Value {
        let repo = self.repo;
        json!({
            "id": repo.id,
            "owner": { "login": repo.owner },
            "name": repo.name,
            "full_name": format!("{}/{}", repo.owner, repo.name),
            "description": repo.description,
            "private": repo.private,
            "visibility": repo.visibility,
            "default_branch": repo.default_branch,
            "ai_review": self.ai_review,
            "chat_room": repo.chat_room,
            "chat_via": self.chat_via,
            "empty": self.empty,
            "fork": repo.fork_of.is_some(),
            "parent_id": repo.fork_of,
            "html_url": format!("{}/{}/{}", self.base, repo.owner, repo.name),
            "clone_url": self.clone_url,
            "created": repo.created,
            "updated": repo.updated,
            "permission": self.permission,
            "permissions": {
                "admin": self.permission >= Permission::Admin,
                "push": self.permission >= Permission::Write,
                "pull": self.permission >= Permission::Read,
            },
        })
    }
}

#[cfg(test)]
mod tests;
