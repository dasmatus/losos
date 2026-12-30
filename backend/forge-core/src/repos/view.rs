//! A repository as the API shows it.

use crate::github::Progress;
use crate::records::{Permission, Repo};
use alloc::format;
use alloc::string::String;
use serde_json::{json, Value};

/// Where the caller reached the box.
#[derive(Debug, Clone, Copy)]
pub struct Origin<'a> {
    scheme: &'a str,
    host: &'a str,
    /// Where the pages start (`/repos`), with no slash at the end.
    base: &'a str,
}

impl<'a> Origin<'a> {
    #[must_use]
    pub fn new(scheme: &'a str, host: &'a str, base: &'a str) -> Origin<'a> {
        Origin { scheme, host, base }
    }

    /// The address a clone of `repo` uses.
    #[must_use]
    pub fn clone_url(&self, repo: &Repo) -> String {
        format!(
            "{}://{}{}/{}/{}.git",
            self.scheme,
            self.host,
            self.base,
            repo.owner(),
            repo.name()
        )
    }
}

/// A repository with what its record does not say.
#[derive(Debug, Clone)]
pub struct RepoView<'a> {
    repo: &'a Repo,
    /// What the caller may do there.
    permission: Permission,
    /// It has no branch and no tag.
    empty: bool,
    ai_review: bool,
    /// The server its chat room is joined over.
    chat_via: Option<String>,
    /// An import that has not finished.
    importing: Option<Progress>,
    origin: Origin<'a>,
}

impl<'a> RepoView<'a> {
    /// A repository with something in it, no AI review and no chat room.
    #[must_use]
    pub fn new(repo: &'a Repo, permission: Permission, origin: Origin<'a>) -> RepoView<'a> {
        RepoView {
            repo,
            permission,
            empty: false,
            ai_review: false,
            chat_via: None,
            importing: None,
            origin,
        }
    }

    #[must_use]
    pub fn with_empty(mut self, empty: bool) -> Self {
        self.empty = empty;
        self
    }

    #[must_use]
    pub fn with_ai_review(mut self, ai_review: bool) -> Self {
        self.ai_review = ai_review;
        self
    }

    #[must_use]
    pub fn with_chat_via(mut self, chat_via: Option<String>) -> Self {
        self.chat_via = chat_via;
        self
    }

    #[must_use]
    pub fn with_importing(mut self, importing: Option<Progress>) -> Self {
        self.importing = importing;
        self
    }

    #[must_use]
    pub fn json(&self) -> Value {
        let repo = self.repo;
        json!({
            "id": repo.id(),
            "owner": { "login": repo.owner() },
            "name": repo.name(),
            "full_name": format!("{}/{}", repo.owner(), repo.name()),
            "description": repo.description(),
            "private": repo.private(),
            "visibility": repo.visibility(),
            "default_branch": repo.default_branch(),
            "ai_review": self.ai_review,
            "chat_room": repo.chat_room(),
            "chat_via": self.chat_via,
            "importing": self.importing,
            "empty": self.empty,
            "fork": repo.fork_of().is_some(),
            "parent_id": repo.fork_of(),
            "html_url": format!("{}/{}/{}", self.origin.base, repo.owner(), repo.name()),
            "clone_url": self.origin.clone_url(repo),
            "created": repo.created(),
            "updated": repo.updated(),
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
