//! What lososd asks LosOS Repos for, each as one GraphQL field.

use serde_json::{json, Value};

/// One request to LosOS Repos's GraphQL API, made with the admin token
/// (`backend/src/forge/graph/schema/`).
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
    /// ([`crate::app_repo`]). An existing one is left as it is, visibility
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
    /// name: clone and push, and read who it belongs to.
    CreateToken { login: String, name: String },
    /// One repository as `login` sees it, with their permissions on it.
    RepoAs {
        login: String,
        owner: String,
        name: String,
    },
    /// Link a repository to a chat room (`crate::repos_rooms`), as `login`,
    /// who must be its administrator. An empty `room` unlinks it.
    SetChatRoom {
        login: String,
        owner: String,
        name: String,
        room: String,
    },
}

impl GitOp {
    /// The field of the schema that answers this.
    pub(crate) fn field(&self) -> &'static str {
        match self {
            GitOp::EnsureUser { .. } => "adminAccountEnsure",
            GitOp::EnsureRepo { .. } | GitOp::EnsureAppRepo { .. } => "adminRepoEnsure",
            GitOp::ListRepos { .. } => "accountRepos",
            GitOp::SearchRepos { .. } => "repoSearch",
            GitOp::CreateToken { .. } => "adminTokenCreate",
            GitOp::RepoAs { .. } => "repo",
            GitOp::SetChatRoom { .. } => "repoEdit",
        }
    }

    /// The field and what it is about, as the fake LosOS Repos files its
    /// answers: `adminRepoEnsure notshared/losos-config`.
    pub(crate) fn key(&self) -> String {
        let about = match self {
            GitOp::EnsureUser { login, .. }
            | GitOp::ListRepos { login }
            | GitOp::SearchRepos { login, .. }
            | GitOp::CreateToken { login, .. } => login.clone(),
            GitOp::EnsureRepo { owner, name, .. }
            | GitOp::EnsureAppRepo { owner, name }
            | GitOp::RepoAs { owner, name, .. }
            | GitOp::SetChatRoom { owner, name, .. } => format!("{owner}/{name}"),
        };
        format!("{} {about}", self.field())
    }

    /// The person LosOS Repos should answer as, when not the administrator.
    /// `None` also for a login that could not travel in a header.
    pub(crate) fn acting_as(&self) -> Option<&str> {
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

    /// The document, which picks what the callers read and no more.
    pub(crate) fn document(&self) -> &'static str {
        match self {
            GitOp::EnsureUser { .. } => {
                "mutation($login: String!, $input: AccountInput!) { \
                 adminAccountEnsure(login: $login, input: $input) { login } }"
            }
            GitOp::EnsureRepo { .. } | GitOp::EnsureAppRepo { .. } => {
                "mutation($login: String!, $repo: String!, $input: EnsuredRepoInput!) { \
                 adminRepoEnsure(login: $login, repo: $repo, input: $input) { name } }"
            }
            GitOp::ListRepos { .. } => {
                "query($login: String!) { \
                 accountRepos(login: $login) { name owner { login } private description } }"
            }
            GitOp::SearchRepos { .. } => {
                "query($q: String, $limit: Int) { repoSearch(q: $q, limit: $limit) { \
                 data { name owner { login } private description } } }"
            }
            GitOp::CreateToken { .. } => {
                "mutation($login: String!, $input: TokenInput!) { \
                 adminTokenCreate(login: $login, input: $input) { token } }"
            }
            GitOp::RepoAs { .. } => {
                "query($owner: String!, $repo: String!) { repo(owner: $owner, repo: $repo) { \
                 visibility chat_room permissions { admin } } }"
            }
            GitOp::SetChatRoom { .. } => {
                "mutation($owner: String!, $repo: String!, $input: RepoEditInput!) { \
                 repoEdit(owner: $owner, repo: $repo, input: $input) { chat_room } }"
            }
        }
    }

    /// The document's variables.
    #[must_use]
    pub fn variables(&self) -> Value {
        match self {
            GitOp::EnsureUser {
                login,
                full_name,
                email,
                admin,
            } => {
                let mut input = json!({ "full_name": full_name, "email": email });
                if let Some(admin) = admin {
                    input["admin"] = json!(admin);
                }
                json!({ "login": login, "input": input })
            }
            GitOp::EnsureRepo {
                owner,
                name,
                branch,
            } => Self::private_repo(owner, name, branch, Self::config_description()),
            GitOp::EnsureAppRepo { owner, name } => Self::private_repo(
                owner,
                name,
                crate::app_repo::Kept::Branch.as_str(),
                crate::app_repo::Kept::Description.as_str(),
            ),
            GitOp::ListRepos { login } => json!({ "login": login }),
            GitOp::SearchRepos { query, limit, .. } => json!({ "q": query, "limit": limit }),
            GitOp::CreateToken { login, name } => json!({ "login": login, "input": {
                "name": name,
                "scopes": crate::devices::GIT_SCOPES,
                "replace": true,
            }}),
            GitOp::RepoAs { owner, name, .. } => json!({ "owner": owner, "repo": name }),
            GitOp::SetChatRoom {
                owner, name, room, ..
            } => json!({ "owner": owner, "repo": name, "input": { "chat_room": room } }),
        }
    }

    fn private_repo(owner: &str, name: &str, branch: &str, description: &str) -> Value {
        json!({ "login": owner, "repo": name, "input": {
            "private": true,
            "default_branch": branch,
            "description": description,
        }})
    }

    /// What a fresh configuration repository is described as.
    fn config_description() -> &'static str {
        "This box's NixOS configuration. LosOS commits every change here; push to this branch and the box picks it up."
    }

    /// The body to post to LosOS Repos's `/api/graphql`.
    pub(crate) fn body(&self) -> String {
        json!({ "query": self.document(), "variables": self.variables() }).to_string()
    }
}

#[cfg(test)]
mod tests;
