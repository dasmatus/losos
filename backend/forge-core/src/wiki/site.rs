//! A wiki as a site of its own, and its line in the box's directory.

use super::{PageName, PageView, Pages};
use crate::access::Refusal;
use crate::git::Commit;
use crate::records::{Permission, Repo};
use alloc::format;
use alloc::string::{String, ToString};
use serde_json::{json, Value};

/// The wiki of a repository.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Site<'a>(pub &'a Repo);

impl Site<'_> {
    /// The branch a new wiki starts on.
    #[must_use]
    pub fn first_branch() -> &'static str {
        "main"
    }

    /// The wiki's published site, beside LosOS Repos's pages: the admin UI's
    /// wiki/ page, served by nginx to whoever may read it.
    #[must_use]
    pub fn html_url(&self) -> String {
        format!("/wiki/{}/{}", self.0.owner, self.0.name)
    }

    /// Where the wiki is cloned from, next to its repository's `code`.
    #[must_use]
    pub fn clone_url(code: &str) -> String {
        match code.strip_suffix(".git") {
            Some(base) => format!("{base}.wiki.git"),
            None => code.to_string(),
        }
    }

    /// Whether someone who may read the wiki may change it.
    ///
    /// # Errors
    /// That they may not.
    pub fn check_writable(permission: Permission) -> Result<(), Refusal> {
        if permission < Permission::Write {
            return Err(Refusal::forbidden(
                "You may read this wiki but not change it.",
            ));
        }
        Ok(())
    }

    /// Where the wiki stands in the directory: by owner, then by name,
    /// whatever their case.
    #[must_use]
    pub fn order(&self) -> (String, String) {
        (self.0.owner.to_lowercase(), self.0.name.to_lowercase())
    }

    /// The wiki in the directory.
    #[must_use]
    pub fn row(&self, permission: Permission, pages: &Pages, last: Option<&Commit>) -> Value {
        let repo = self.0;
        json!({
            "owner": repo.owner,
            "repo": repo.name,
            "full_name": format!("{}/{}", repo.owner, repo.name),
            "description": repo.description,
            "visibility": repo.visibility,
            "writable": permission >= Permission::Write,
            "pages": pages.listed().count(),
            "home": pages.home(),
            "updated": last.map(PageView::change),
            "html_url": self.html_url(),
        })
    }

    /// One result of a search: the page `name`, with the line that matched
    /// when it was not the title.
    #[must_use]
    pub fn hit(&self, name: &str, line: Option<(usize, String)>) -> Value {
        json!({
            "owner": self.0.owner,
            "repo": self.0.name,
            "page": name,
            "title": PageName::title(name),
            "line": line.as_ref().map(|found| found.0),
            "text": line.map(|found| found.1),
            "html_url": format!("{}/{name}", self.html_url()),
        })
    }

    #[cfg(test)]
    pub(super) fn sample() -> Repo {
        Repo {
            id: 1,
            owner_id: 1,
            owner: "Eva".into(),
            name: "Garden".into(),
            description: "Beds".into(),
            private: true,
            visibility: crate::records::Visibility::Private,
            default_branch: "main".into(),
            fork_of: None,
            created: String::new(),
            updated: String::new(),
            chat_room: None,
        }
    }
}

#[cfg(test)]
mod tests;
