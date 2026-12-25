//! The GraphQL document each request sends to LosOS Repos.

use super::GitOp;

impl GitOp {
    /// The document, which picks what the callers read and no more.
    pub(super) fn document(&self) -> &'static str {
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
}
