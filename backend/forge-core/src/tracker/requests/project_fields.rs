//! A new project or a change to one.

use super::look::Look;
use super::repo_name::RepoName;
use crate::access::Refusal;
use crate::tracker::records::ProjectEdit;
use crate::tracker::{Keys, Patch};
use alloc::string::String;
use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ProjectFields {
    key: Option<String>,
    name: Option<String>,
    description: Option<String>,
    color: Option<String>,
    visibility: Option<String>,
    lead: Patch<String>,
    archived: Option<bool>,
    /// `owner/name` to link when making it.
    repo: Option<String>,
}

impl ProjectFields {
    #[must_use]
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    #[must_use]
    pub fn color(&self) -> Option<&str> {
        self.color.as_deref()
    }

    #[must_use]
    pub fn visibility(&self) -> Option<&str> {
        self.visibility.as_deref()
    }

    #[must_use]
    pub fn lead(&self) -> &Patch<String> {
        &self.lead
    }

    /// The name of a new project, trimmed, once its looks are checked.
    ///
    /// # Errors
    /// What is wrong with its name, colour or visibility.
    pub fn new_name(&self) -> Result<&str, Refusal> {
        let name = self.name.as_deref().map_or("", str::trim);
        Self::check_name(name)?;
        self.check_looks()?;
        Ok(name)
    }

    /// The key a new project is to have, upper case; `None` when one is to
    /// be made from its name.
    ///
    /// # Errors
    /// When it is no key.
    pub fn new_key(&self) -> Result<Option<String>, Refusal> {
        let key = self.key.as_deref().map_or("", str::trim);
        if key.is_empty() {
            return Ok(None);
        }
        let key = key.to_ascii_uppercase();
        if !Keys::is_project(&key) {
            return Err(Refusal::bad(
                "A key is 2 to 6 letters or digits, a letter first.",
            ));
        }
        Ok(Some(key))
    }

    /// The owner and name of the repository to link to a new project.
    ///
    /// # Errors
    /// When it is not written `owner/name`.
    pub fn new_repo(&self) -> Result<Option<(&str, &str)>, Refusal> {
        match self.repo.as_deref() {
            None | Some("") => Ok(None),
            Some(repo) => RepoName::split(repo).map(Some),
        }
    }

    /// Whether a project there is can be changed so.
    ///
    /// # Errors
    /// What is wrong with its colour, visibility or name.
    pub fn check_edit(&self) -> Result<(), Refusal> {
        self.check_looks()?;
        self.name.as_deref().map_or(Ok(()), Self::check_name)
    }

    /// What the store is to change, with the new lead's id.
    #[must_use]
    pub fn edit(&self, lead: Patch<i64>) -> ProjectEdit<'_> {
        ProjectEdit::build()
            .name(self.name.as_deref().map(str::trim))
            .description(self.description.as_deref())
            .color(self.color.as_deref())
            .visibility(self.visibility.as_deref())
            .lead(lead)
            .archived(self.archived)
            .done()
    }

    fn check_name(name: &str) -> Result<(), Refusal> {
        if name.trim().is_empty() || name.chars().count() > 80 {
            return Err(Refusal::bad(
                "A project needs a name of up to 80 characters.",
            ));
        }
        Ok(())
    }

    fn check_looks(&self) -> Result<(), Refusal> {
        Look::check_color(self.color.as_deref())?;
        match self.visibility.as_deref() {
            None | Some("private" | "internal") => Ok(()),
            Some(_) => Err(Refusal::bad("A project is private or internal.")),
        }
    }
}

#[cfg(test)]
mod tests;
