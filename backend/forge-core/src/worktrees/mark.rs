//! A worktree recorded by hand.

use super::Label;
use crate::Names;
use alloc::string::{String, ToString};
use serde::Deserialize;

/// The body of a `PUT` on a repository's worktrees.
#[derive(Debug, Clone, Deserialize)]
pub struct Mark {
    pub name: String,
    #[serde(default)]
    pub computer: String,
    pub branch: String,
}

impl Mark {
    /// The worktree's and the computer's names, cleaned; the computer's is
    /// empty when none was given.
    ///
    /// # Errors
    /// Which of the names, or the branch's, is refused.
    pub fn checked(&self) -> Result<(String, String), String> {
        let name = Label::clean(&self.name).ok_or("Name the worktree.")?;
        let computer = if self.computer.trim().is_empty() {
            String::new()
        } else {
            Label::clean(&self.computer)
                .ok_or_else(|| "That computer name is too long.".to_string())?
        };
        Names::branch(&self.branch)?;
        Ok((name, computer))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mark_names_a_worktree_a_computer_and_a_branch_git_takes() {
        let mark = |name: &str, computer: &str, branch: &str| Mark {
            name: name.into(),
            computer: computer.into(),
            branch: branch.into(),
        };
        assert_eq!(
            mark(" fix ", " ", "main").checked(),
            Ok(("fix".into(), String::new()))
        );
        assert_eq!(
            mark(" ", "", "main").checked(),
            Err("Name the worktree.".into())
        );
        assert_eq!(
            mark("w", &"x".repeat(101), "main").checked(),
            Err("That computer name is too long.".into())
        );
        assert!(mark("w", "laptop", "a..b").checked().is_err());
    }
}
