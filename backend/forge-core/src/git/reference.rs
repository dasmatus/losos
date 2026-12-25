//! Branches and tags, and how they moved.

use super::words::Words;
use crate::paths::CommitId;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// One ref and the object it points at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ref {
    pub name: String,
    pub sha: String,
}

impl Ref {
    /// `main` → `refs/heads/main`.
    #[must_use]
    pub fn head(branch: &str) -> String {
        format!("refs/heads/{branch}")
    }

    /// Asks for every branch and tag, with what each points at.
    #[must_use]
    pub fn list_args() -> Vec<String> {
        Words::of(&[
            "for-each-ref",
            "--format=%(objectname) %(refname)",
            "refs/heads",
            "refs/tags",
        ])
    }

    /// The answer to [`Ref::list_args`].
    #[must_use]
    pub fn parse_list(out: &str) -> Vec<Ref> {
        out.lines()
            .filter_map(|line| line.split_once(' '))
            .map(|(sha, name)| Ref {
                name: name.to_string(),
                sha: sha.to_string(),
            })
            .collect()
    }

    /// Points `HEAD` at `branch`.
    #[must_use]
    pub fn set_head_args(branch: &str) -> Vec<String> {
        Words::of(&["symbolic-ref", "HEAD", &Self::head(branch)])
    }

    /// Moves `branch` from `old` to `new`, refused when the branch moved in
    /// between. An `old` of "" is a branch that must not be there yet.
    #[must_use]
    pub fn move_args(branch: &str, new: &str, old: &str) -> Vec<String> {
        Words::of(&["update-ref", &Self::head(branch), new, old])
    }

    /// Deletes `branch` if it is still at `old`.
    #[must_use]
    pub fn delete_args(branch: &str, old: &str) -> Vec<String> {
        Words::of(&["update-ref", "-d", &Self::head(branch), old])
    }

    /// How the refs moved between two looks, as `(name, old, new)` with the
    /// all-zero id for "none", the shape git's own hooks use.
    #[must_use]
    pub fn changes(before: &[Ref], after: &[Ref]) -> Vec<(String, String, String)> {
        let mut out = Vec::new();
        for now in after {
            match before.iter().find(|was| was.name == now.name) {
                Some(was) if was.sha == now.sha => {}
                Some(was) => out.push((now.name.clone(), was.sha.clone(), now.sha.clone())),
                None => out.push((
                    now.name.clone(),
                    CommitId::none().to_string(),
                    now.sha.clone(),
                )),
            }
        }
        for was in before {
            if !after.iter().any(|now| now.name == was.name) {
                out.push((
                    was.name.clone(),
                    was.sha.clone(),
                    CommitId::none().to_string(),
                ));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::Ref;
    use alloc::vec;

    struct Sample;

    impl Sample {
        fn at(name: &str, sha: &str) -> Ref {
            Ref {
                name: name.into(),
                sha: sha.into(),
            }
        }
    }

    #[test]
    fn ref_changes_name_every_move() {
        let before = [
            Sample::at("refs/heads/main", "a"),
            Sample::at("refs/heads/old", "b"),
        ];
        let after = [
            Sample::at("refs/heads/main", "c"),
            Sample::at("refs/heads/new", "d"),
        ];
        let zero = "0".repeat(40);
        assert_eq!(
            Ref::changes(&before, &after),
            vec![
                ("refs/heads/main".into(), "a".into(), "c".into()),
                ("refs/heads/new".into(), zero.clone(), "d".into()),
                ("refs/heads/old".into(), "b".into(), zero),
            ]
        );
        assert_eq!(Ref::changes(&before, &before).len(), 0);
    }

    #[test]
    fn a_list_of_refs_is_read_line_by_line() {
        assert_eq!(
            Ref::parse_list("aa refs/heads/main\nbb refs/tags/v1\n"),
            [
                Sample::at("refs/heads/main", "aa"),
                Sample::at("refs/tags/v1", "bb")
            ]
        );
        assert_eq!(Ref::parse_list("").len(), 0);
    }
}
