//! A new issue or a change to one, as the page sends it.

use super::NumberIn;
use crate::access::Refusal;
use crate::tracker::Patch;
use alloc::string::String;
use alloc::vec::Vec;
use serde::Deserialize;

/// A new issue or a change. Absent leaves a field; `null` clears it.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct IssueFields {
    pub project: Option<String>,
    pub title: Option<String>,
    pub body: Option<String>,
    /// A state id.
    pub state: Option<i64>,
    /// The first state of a category: `done`, `started`, ...
    pub category: Option<String>,
    pub priority: Option<i64>,
    pub estimate: Patch<i64>,
    /// A login, `me`, or `null`.
    pub assignee: Patch<String>,
    pub cycle: Patch<i64>,
    /// A key, or `null`.
    pub parent: Patch<String>,
    pub due: Patch<String>,
    pub sort: Option<f64>,
    /// Label names; a missing one is made.
    pub labels: Option<Vec<String>>,
    pub add_labels: Vec<String>,
    pub remove_labels: Vec<String>,
    /// `owner/name`: give a new issue that repository's next number too.
    /// Left out in a project of one repository, that one; `""`, none.
    pub repo: Option<String>,
}

impl IssueFields {
    /// The key of the project a new issue goes in.
    ///
    /// # Errors
    /// When none is named.
    pub fn project_key(&self) -> Result<&str, Refusal> {
        self.project
            .as_deref()
            .ok_or_else(|| Refusal::bad("Say which project the issue is in."))
    }

    /// Whether a new issue has a title.
    ///
    /// # Errors
    /// When it has none.
    pub fn check_titled(&self) -> Result<(), Refusal> {
        if self.title.as_deref().is_none_or(|t| t.trim().is_empty()) {
            return Err(Refusal::bad("An issue needs a title."));
        }
        Ok(())
    }

    /// What someone who may only read the project may give a new issue: its
    /// words and its repository. The rest is for the project's writers.
    #[must_use]
    pub fn words_only(&self) -> IssueFields {
        IssueFields {
            project: self.project.clone(),
            title: self.title.clone(),
            body: self.body.clone(),
            repo: self.repo.clone(),
            ..IssueFields::default()
        }
    }

    /// Where a new issue gets a number too.
    ///
    /// # Errors
    /// When the repository is not written `owner/name`.
    pub fn number_in(&self) -> Result<NumberIn<'_>, Refusal> {
        NumberIn::asked(self.repo.as_deref())
    }
}

#[cfg(test)]
mod tests;
