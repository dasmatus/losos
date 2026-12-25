//! The checkout a push came from.

use super::Label;
use crate::paths::CommitId;
use crate::wire::Push;
use alloc::string::{String, ToString};

/// What a push that named its worktree says about it.
#[derive(losos_fields::Fields, Debug, Clone, PartialEq, Eq)]
#[fields(parts)]
pub struct Checkout {
    name: String,
    /// Empty when the push did not say.
    computer: String,
    /// The last branch the push updated is the one the worktree is on.
    branch: String,
    head: String,
}

impl Checkout {
    /// The worktree and computer a push's options name.
    #[must_use]
    pub fn named_in(options: &[String]) -> Option<(String, String)> {
        let get = |key: &str| {
            options.iter().rev().find_map(|option| {
                option
                    .strip_prefix(key)?
                    .strip_prefix('=')
                    .and_then(Label::clean)
            })
        };
        Some((get("worktree")?, get("computer").unwrap_or_default()))
    }

    /// The checkout the start of a push's body names; `None` when it names
    /// none, or pushed no branch.
    #[must_use]
    pub fn of_push(preamble: &[u8]) -> Option<Checkout> {
        let push = Push::parse(preamble)?;
        let (name, computer) = Self::named_in(push.options())?;
        push.updates()
            .iter()
            .rev()
            .filter(|update| *update.new() != CommitId::none())
            .find_map(|update| {
                update
                    .name()
                    .strip_prefix("refs/heads/")
                    .map(|branch| (update.new().clone(), branch.to_string()))
            })
            .map(|(head, branch)| Checkout {
                name,
                computer,
                branch,
                head,
            })
    }
}

#[cfg(test)]
mod tests;
