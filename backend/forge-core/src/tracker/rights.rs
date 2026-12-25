//! What a person is told when they may not do something in a project. One
//! they may not even read is not there at all.

use crate::access::Refusal;
use crate::records::Permission;

/// The refusals, each from what the person may do (`held`).
pub struct Rights;

impl Rights {
    /// `what` of a project, for someone who needs `need` to see it.
    ///
    /// # Errors
    /// That there is no such thing.
    pub fn sees(held: Permission, need: Permission, what: &str) -> Result<(), Refusal> {
        if held < need {
            return Err(Refusal::missing(what));
        }
        Ok(())
    }

    /// The project itself.
    ///
    /// # Errors
    /// That there is no such project, or that `need` is not theirs.
    pub fn project(held: Permission, need: Permission) -> Result<(), Refusal> {
        Self::sees(held, Permission::Read, "project")?;
        if held < need {
            return Err(Refusal::forbidden(match need {
                Permission::Admin => "Only the project's administrators may do this.",
                _ => "You may read this project but not change it.",
            }));
        }
        Ok(())
    }

    /// One of its issues.
    ///
    /// # Errors
    /// That there is no such issue, or that they may only read it.
    pub fn issue(held: Permission, need: Permission) -> Result<(), Refusal> {
        Self::sees(held, Permission::Read, "issue")?;
        if held < need {
            return Err(Refusal::forbidden(
                "You may read this issue but not change it.",
            ));
        }
        Ok(())
    }

    /// Changing a comment, their `own` or another's.
    ///
    /// # Errors
    /// That there is no such comment, or that it is another's.
    pub fn comment(held: Permission, own: bool) -> Result<(), Refusal> {
        Self::sees(held, Permission::Read, "comment")?;
        if !own && held < Permission::Admin {
            return Err(Refusal::forbidden(
                "Only who wrote a comment may change it.",
            ));
        }
        Ok(())
    }

    /// Changing the states of its workflow.
    ///
    /// # Errors
    /// That they do not run the project.
    pub fn workflow(held: Permission) -> Result<(), Refusal> {
        if held < Permission::Admin {
            return Err(Refusal::forbidden(
                "Only the project's administrators may change its workflow.",
            ));
        }
        Ok(())
    }

    /// Linking a repository, by what they may do in that repository.
    ///
    /// # Errors
    /// That they do not run the repository.
    pub fn link(held: Permission) -> Result<(), Refusal> {
        if held < Permission::Admin {
            return Err(Refusal::forbidden(
                "Only the repository's administrators may link it.",
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
