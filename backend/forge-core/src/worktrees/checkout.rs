//! The checkout a push came from.

use super::Label;
use crate::paths::CommitId;
use crate::wire::Push;
use alloc::string::{String, ToString};

/// What a push that named its worktree says about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checkout {
    pub name: String,
    /// Empty when the push did not say.
    pub computer: String,
    /// The last branch the push updated is the one the worktree is on.
    pub branch: String,
    pub head: String,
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
        let (name, computer) = Self::named_in(&push.options)?;
        push.updates
            .iter()
            .rev()
            .filter(|update| update.new != CommitId::none())
            .find_map(|update| {
                update
                    .name
                    .strip_prefix("refs/heads/")
                    .map(|branch| (update.new.clone(), branch.to_string()))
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
mod tests {
    use super::*;
    use crate::wire::PktLine;
    use alloc::format;
    use alloc::vec::Vec;

    fn push(option: &str) -> Vec<u8> {
        let zero = CommitId::none();
        let head = "a".repeat(40);
        let mut body = PktLine::of(&format!(
            "{zero} {head} refs/heads/fix\0report-status push-options\n"
        ));
        body.extend(PktLine::of(&format!("{zero} {head} refs/tags/v1\n")));
        body.extend(PktLine::of(&format!("{head} {zero} refs/heads/old\n")));
        body.extend(PktLine::flush());
        body.extend(PktLine::of(&format!("{option}\n")));
        body.extend(PktLine::flush());
        body
    }

    #[test]
    fn options_name_a_worktree_and_its_computer() {
        let options = ["worktree=fix-backup", "computer=laptop", "ci.skip"].map(String::from);
        assert_eq!(
            Checkout::named_in(&options),
            Some(("fix-backup".to_string(), "laptop".to_string()))
        );
        assert_eq!(Checkout::named_in(&[]), None);
        assert_eq!(Checkout::named_in(&["worktree=".into()]), None);
        assert_eq!(
            Checkout::named_in(&["worktree=x".into()]),
            Some(("x".to_string(), String::new()))
        );
    }

    #[test]
    fn the_last_branch_pushed_is_the_one_the_worktree_is_on() {
        let found = Checkout::of_push(&push("worktree=w")).unwrap();
        assert_eq!(found.branch, "fix");
        assert_eq!(found.head, "a".repeat(40));
        assert_eq!((found.name.as_str(), found.computer.as_str()), ("w", ""));
        assert_eq!(Checkout::of_push(&push("ci.skip")), None);
        assert_eq!(Checkout::of_push(b"garbage"), None);
    }
}
