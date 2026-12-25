//! What lososd asks LosOS Repos's API: the requests, where each goes and
//! who it is made as.

mod body;

use crate::percent::PercentEncode as _;
use alloc::format;
use alloc::string::String;

/// One request to LosOS Repos's API, made with the admin token
/// (`backend/src/forge/api.rs`, the `/api/v1/admin/` routes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GitOp {
    /// Make sure an account exists, with this name and address when they
    /// are given (an empty one leaves what is there), and an administrator
    /// or not when `admin` says.
    EnsureUser {
        login: String,
        full_name: String,
        email: String,
        admin: Option<bool>,
    },
    /// Make sure a private repository exists under `owner`.
    EnsureRepo {
        owner: String,
        name: String,
        branch: String,
    },
    /// Make sure an app's private repository exists under `owner`
    /// ([`super::AppRepo`]). An existing one is left as it is, visibility
    /// included.
    EnsureAppRepo { owner: String, name: String },
    /// The repositories an account owns, private ones included. The
    /// sidebar's pin picker reads it.
    ListRepos { login: String },
    /// The repositories `login` may read whose owner, name or description
    /// holds `query`, newest first, at most `limit`. Asked as that person
    /// (`X-Losos-As`), so LosOS Repos applies their permissions, not the
    /// administrator's.
    SearchRepos {
        login: String,
        query: String,
        limit: u32,
    },
    /// A token for one of `login`'s computers, replacing one of the same
    /// name, for what `scopes` allows.
    CreateToken {
        login: String,
        name: String,
        scopes: [&'static str; 2],
    },
    /// One repository as `login` sees it, with their permissions on it.
    RepoAs {
        login: String,
        owner: String,
        name: String,
    },
    /// Link a repository to a chat room, as `login`, who must be its
    /// administrator. An empty `room` unlinks it.
    SetChatRoom {
        login: String,
        owner: String,
        name: String,
        room: String,
    },
}

impl GitOp {
    /// Method and path under LosOS Repos's origin.
    #[must_use]
    pub fn route(&self) -> (&'static str, String) {
        match self {
            GitOp::EnsureUser { login, .. } => ("PUT", format!("/api/v1/admin/users/{login}")),
            GitOp::EnsureRepo { owner, name, .. } | GitOp::EnsureAppRepo { owner, name } => {
                ("PUT", format!("/api/v1/admin/users/{owner}/repos/{name}"))
            }
            GitOp::ListRepos { login } => ("GET", format!("/api/v1/users/{login}/repos")),
            GitOp::SearchRepos { query, limit, .. } => (
                "GET",
                format!(
                    "/api/v1/repos/search?q={}&limit={limit}",
                    query.percent_encoded()
                ),
            ),
            GitOp::CreateToken { login, .. } => {
                ("POST", format!("/api/v1/admin/users/{login}/tokens"))
            }
            GitOp::RepoAs { owner, name, .. } => ("GET", format!("/api/v1/repos/{owner}/{name}")),
            GitOp::SetChatRoom { owner, name, .. } => {
                ("PATCH", format!("/api/v1/repos/{owner}/{name}"))
            }
        }
    }

    /// The person LosOS Repos should answer as, when not the administrator.
    /// `None` also for a login that could not travel in a header.
    #[must_use]
    pub fn acting_as(&self) -> Option<&str> {
        match self {
            GitOp::SearchRepos { login, .. }
            | GitOp::RepoAs { login, .. }
            | GitOp::SetChatRoom { login, .. }
                if !login.is_empty()
                    && login
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte)) =>
            {
                Some(login)
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests;
