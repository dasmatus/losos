//! What a pull request was replaced by, and the comment that says so.

use crate::records::Repo;
use alloc::format;
use alloc::string::{String, ToString};

/// The pull request or the commit that said `Replaces #12`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Replacement {
    /// By its number.
    Pull(i64),
    /// By its full SHA.
    Commit(String),
}

impl Replacement {
    /// The comment left on a pull request of `old`, with a link to the
    /// replacement in `new`. A private repository is not named elsewhere.
    #[must_use]
    pub fn comment(&self, old: &Repo, new: &Repo) -> String {
        if old.id() != new.id() && new.private() {
            return "Replaced by a change in a private repository.".to_string();
        }
        let path = format!("{}/{}", new.owner(), new.name());
        let elsewhere = if old.id() == new.id() { "" } else { &path };
        match self {
            Replacement::Pull(number) => {
                format!("Replaced by [{elsewhere}#{number}](/repos/{path}/pulls/{number}).")
            }
            Replacement::Commit(sha) => {
                let short = sha.get(..7).unwrap_or(sha);
                let at = if elsewhere.is_empty() { "" } else { "@" };
                format!("Replaced by [{elsewhere}{at}{short}](/repos/{path}/commits?sha={sha}).")
            }
        }
    }
}
