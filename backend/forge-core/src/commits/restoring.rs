//! Taking a branch back to how it was at one of its commits: a new commit
//! with the old files on top, so what came after stays in the history.

use crate::git::Commit;
use crate::names::Names;
use crate::pulls::Refusal;
use alloc::format;
use alloc::string::String;
use serde::Deserialize;

/// What the page sends to take a branch back.
#[derive(Debug, Clone, Deserialize, losos_fields::Fields)]
#[fields(get(branch), new)]
pub struct RestoreAsk {
    branch: String,
    /// The branch's commit the person saw; refused if it moved.
    head_commit_id: String,
}

impl RestoreAsk {
    /// # Errors
    /// That git would not take the branch's name.
    pub fn check(&self) -> Result<(), Refusal> {
        Names::branch(&self.branch)
            .map(|_| ())
            .map_err(Refusal::bad)
    }

    /// Whether the person saw `head`, the commit the branch is at.
    ///
    /// # Errors
    /// That the branch moved on meanwhile.
    pub fn saw(&self, head: &str) -> Result<(), Refusal> {
        if self.head_commit_id == head {
            return Ok(());
        }
        Err(self.moved())
    }

    #[must_use]
    pub fn moved(&self) -> Refusal {
        Refusal::conflict(format!(
            "{} has new commits. Look at them, then try again.",
            self.branch
        ))
    }

    #[must_use]
    pub fn not_allowed() -> Refusal {
        Refusal::forbidden("Only people who may push can take a branch back.")
    }
}

/// The branch asked for and the commit it goes back to.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(new)]
pub struct Restoring<'a> {
    branch: &'a str,
    commit: &'a Commit,
}

impl Restoring<'_> {
    fn short(&self) -> &str {
        self.commit.sha().get(..7).unwrap_or(self.commit.sha())
    }

    /// Whether there is something to take back: the branch holds the commit
    /// and its files are different now.
    ///
    /// # Errors
    /// What is in the way.
    pub fn check(&self, holds: bool, same_files: bool) -> Result<(), Refusal> {
        if !holds {
            return Err(Refusal::bad(format!(
                "{} is not a commit of {}.",
                self.short(),
                self.branch
            )));
        }
        if same_files {
            return Err(Refusal::bad(format!(
                "The files of {} are already as they were at {}.",
                self.branch,
                self.short()
            )));
        }
        Ok(())
    }

    /// The message of the commit that takes it back.
    #[must_use]
    pub fn message(&self) -> String {
        format!(
            "Go back to {}: {}\n\nThe files of {} are again as they were at commit {}.",
            self.short(),
            self.commit.subject(),
            self.branch,
            self.commit.sha()
        )
    }
}
