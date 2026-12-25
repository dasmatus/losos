//! A repository as a request names it: `owner/name`.

use crate::access::Refusal;

pub(super) struct RepoName;

impl RepoName {
    /// Its owner and its name.
    pub(super) fn split(repo: &str) -> Result<(&str, &str), Refusal> {
        repo.split_once('/')
            .ok_or_else(|| Refusal::bad("A repository is owner/name."))
    }
}
