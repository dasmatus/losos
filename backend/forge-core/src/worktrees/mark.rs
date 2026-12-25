//! A worktree recorded by hand.

use super::Label;
use crate::Names;
use alloc::string::{String, ToString};
use serde::Deserialize;

/// The body of a `PUT` on a repository's worktrees.
#[derive(Debug, Clone, Deserialize, losos_fields::Fields)]
#[fields(get(branch))]
pub struct Mark {
    name: String,
    #[serde(default)]
    computer: String,
    branch: String,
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
mod tests;
