//! Whether two commits go together, asked without a worktree. The exit
//! codes of these commands are answers.

use super::words::Words;
use crate::paths::CommitId;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// What a merge of two commits would give, made without a worktree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeTree {
    pub tree: String,
    /// Files both sides changed in ways git could not put together.
    pub conflicts: Vec<String>,
}

impl MergeTree {
    /// Asks for the tree a merge of `theirs` into `ours` would have, and the
    /// files it could not merge.
    #[must_use]
    pub fn args(ours: &str, theirs: &str) -> Vec<String> {
        Words::of(&[
            "-c",
            "core.quotePath=false",
            "merge-tree",
            "--write-tree",
            "--name-only",
            "--no-messages",
            ours,
            theirs,
        ])
    }

    /// The answer to [`MergeTree::args`].
    ///
    /// # Errors
    /// That git failed, or gave no tree.
    pub fn parse(code: i32, out: &str, err: &str) -> Result<MergeTree, String> {
        if code != 0 && code != 1 {
            return Err(format!("git merge-tree failed: {}", err.trim()));
        }
        let mut lines = out.lines();
        let tree = lines.next().unwrap_or("").trim().to_string();
        if !CommitId::is_full(&tree) {
            return Err("git merge-tree gave no tree".to_string());
        }
        let mut conflicts: Vec<String> = if code == 1 {
            lines
                .filter(|line| !line.is_empty())
                .map(ToString::to_string)
                .collect()
        } else {
            Vec::new()
        };
        conflicts.dedup();
        Ok(MergeTree { tree, conflicts })
    }
}

/// `git merge-base`: where two commits part, and which came first.
pub struct Ancestry;

impl Ancestry {
    /// Asks for the commit two others left each other at.
    #[must_use]
    pub fn base_args(one: &str, other: &str) -> Vec<String> {
        Words::of(&["merge-base", one, other])
    }

    /// The answer to [`Ancestry::base_args`], `None` for two histories with
    /// nothing in common.
    ///
    /// # Errors
    /// What git said.
    pub fn parse_base(code: i32, out: &str, err: &str) -> Result<Option<String>, String> {
        match code {
            0 => Ok(Some(out.trim().to_string())),
            1 => Ok(None),
            _ => Err(Self::failure(err)),
        }
    }

    /// Asks whether `old` is `new` or one of its ancestors.
    #[must_use]
    pub fn is_ancestor_args(old: &str, new: &str) -> Vec<String> {
        Words::of(&["merge-base", "--is-ancestor", old, new])
    }

    /// The answer to [`Ancestry::is_ancestor_args`].
    ///
    /// # Errors
    /// What git said.
    pub fn parse_is_ancestor(code: i32, err: &str) -> Result<bool, String> {
        match code {
            0 => Ok(true),
            1 => Ok(false),
            _ => Err(Self::failure(err)),
        }
    }

    fn failure(err: &str) -> String {
        format!("git merge-base failed: {}", err.trim())
    }
}

#[cfg(test)]
mod tests {
    use super::{Ancestry, MergeTree};
    use alloc::format;

    #[test]
    fn a_merge_names_its_tree_and_its_conflicts() {
        let tree = "ab".repeat(20);
        let clean = MergeTree::parse(0, &format!("{tree}\n"), "").unwrap();
        assert_eq!(clean.tree, tree);
        assert_eq!(clean.conflicts.len(), 0);
        let torn = MergeTree::parse(1, &format!("{tree}\na.txt\na.txt\n\nb.txt\n"), "").unwrap();
        assert_eq!(torn.conflicts, ["a.txt", "b.txt"]);
        assert_eq!(
            MergeTree::parse(128, "", "fatal: no\n").unwrap_err(),
            "git merge-tree failed: fatal: no"
        );
        assert_eq!(
            MergeTree::parse(0, "", "").unwrap_err(),
            "git merge-tree gave no tree"
        );
    }

    #[test]
    fn an_exit_code_of_one_is_a_no() {
        assert_eq!(
            Ancestry::parse_base(0, "ab\n", "").unwrap().as_deref(),
            Some("ab")
        );
        assert_eq!(Ancestry::parse_base(1, "", "").unwrap(), None);
        assert!(Ancestry::parse_is_ancestor(0, "").unwrap());
        assert!(!Ancestry::parse_is_ancestor(1, "").unwrap());
        assert_eq!(
            Ancestry::parse_is_ancestor(128, "fatal: x\n").unwrap_err(),
            "git merge-base failed: fatal: x"
        );
    }
}
