//! Changing a page: which file is written, with what message, and when a
//! change made by someone else in between stops it.

use super::{Page, PageName, Pages};
use crate::access::Refusal;
use alloc::format;
use alloc::string::{String, ToString};
use serde::Deserialize;

/// A page as it is sent to be saved.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Save {
    text: String,
    /// The page as it was read (its blob), or none for a new page: a page
    /// someone else saved in between is not written over.
    sha: Option<String>,
    message: Option<String>,
}

/// The commit a save or a removal makes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Planned {
    file: String,
    message: String,
}

impl Save {
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// What saving this as the page `name` writes.
    ///
    /// # Errors
    /// That the page is not as it was read.
    pub fn plan(&self, pages: &Pages, name: &str) -> Result<Planned, Refusal> {
        match (pages.named(name), self.sha.as_deref()) {
            (Some(page), Some(sha)) if page.oid() == sha => Ok(Planned {
                file: page.path().to_string(),
                message: self.message_or(format!("Update {}", PageName::title(page.name()))),
            }),
            (Some(_), _) | (None, Some(_)) => Err(Self::changed_meanwhile()),
            (None, None) => Ok(Planned {
                file: format!("{name}.md"),
                message: self.message_or(format!("Add {}", PageName::title(name))),
            }),
        }
    }

    fn message_or(&self, default: String) -> String {
        match self.message.as_deref().map(str::trim) {
            Some(message) if !message.is_empty() => message.chars().take(500).collect(),
            _ => default,
        }
    }

    /// What someone is told whose page changed under them.
    #[must_use]
    pub fn changed_meanwhile() -> Refusal {
        Refusal {
            status: 409,
            message:
                "Someone else saved this page since you opened it. Open it again to see their change."
                    .to_string(),
        }
    }
}

impl Planned {
    #[must_use]
    pub fn file(&self) -> &str {
        &self.file
    }

    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    /// What removing the page `name` takes out; `sha` is the page as it was
    /// read, when the caller says.
    ///
    /// # Errors
    /// That there is no such page, or it is not as it was read.
    pub fn removal(pages: &Pages, name: &str, sha: Option<&str>) -> Result<Planned, Refusal> {
        let page: &Page = pages.named(name).ok_or_else(|| Refusal::missing("page"))?;
        if sha.is_some_and(|sha| sha != page.oid()) {
            return Err(Save::changed_meanwhile());
        }
        Ok(Planned {
            file: page.path().to_string(),
            message: format!("Delete {}", PageName::title(page.name())),
        })
    }
}

#[cfg(test)]
mod tests;
