//! The two branches of a merge, by name.

use super::Refusal;
use crate::names::Names;
use crate::records::Issue;
use alloc::format;
use alloc::string::String;

#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct Branches<'a> {
    head: &'a str,
    base: &'a str,
}

impl<'a> Branches<'a> {
    /// Those a pull request names.
    ///
    /// # Errors
    /// That it names none.
    pub fn of(pull: &'a Issue) -> Result<Branches<'a>, Refusal> {
        match (pull.head_branch().as_deref(), pull.base_branch().as_deref()) {
            (Some(head), Some(base)) => Ok(Branches { head, base }),
            _ => Err(Refusal::bad("The pull request names no branches.")),
        }
    }

    /// Those of a comparison, `base...head`.
    ///
    /// # Errors
    /// That it is no pair, or that git would not accept a name.
    pub fn compared(spec: &'a str) -> Result<Branches<'a>, Refusal> {
        let (base, head) = spec
            .split_once("...")
            .ok_or_else(|| Refusal::bad("Compare two branches as base...head."))?;
        for branch in [base, head] {
            Names::branch(branch).map_err(Refusal::bad)?;
        }
        Ok(Branches { head, base })
    }

    #[must_use]
    pub fn base_gone(&self) -> Refusal {
        Refusal::bad(format!("The branch {} is gone.", self.base))
    }

    /// Someone else moved the base first.
    #[must_use]
    pub fn base_moved(&self) -> Refusal {
        Refusal::conflict(format!("{} moved while merging. Try again.", self.base))
    }

    #[must_use]
    pub fn cannot_fast_forward(&self) -> Refusal {
        Refusal::bad(format!(
            "{} has commits {} lacks, so it cannot fast-forward. Merge or squash instead.",
            self.base, self.head
        ))
    }

    /// Whether the merge git tried went through.
    ///
    /// # Errors
    /// Which files conflict.
    pub fn agree(&self, conflicts: &[String]) -> Result<(), Refusal> {
        if conflicts.is_empty() {
            return Ok(());
        }
        Err(Refusal::conflict(format!(
            "These files conflict: {}. Merge {} into {} and push.",
            conflicts.join(", "),
            self.base,
            self.head
        )))
    }
}
