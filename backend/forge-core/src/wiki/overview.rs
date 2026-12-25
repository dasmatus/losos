//! A wiki's front: whether it is there, and its list of pages.

use super::{PageName, PageView, Pages};
use crate::git::Commit;
use crate::records::Permission;
use alloc::vec::Vec;
use serde_json::{json, Value};

/// What a wiki's front is made from.
#[derive(Debug, Clone, Copy)]
pub struct Overview<'a> {
    /// Whether a page was ever written.
    exists: bool,
    permission: Permission,
    clone_url: &'a str,
    branch: &'a str,
    last: Option<&'a Commit>,
    pages: &'a Pages,
}

impl<'a> Overview<'a> {
    /// A wiki no page was written to yet.
    #[must_use]
    pub fn new(
        pages: &'a Pages,
        permission: Permission,
        clone_url: &'a str,
        branch: &'a str,
    ) -> Overview<'a> {
        Overview {
            exists: false,
            permission,
            clone_url,
            branch,
            last: None,
            pages,
        }
    }

    #[must_use]
    pub fn with_exists(mut self, exists: bool) -> Self {
        self.exists = exists;
        self
    }

    /// The newest change.
    #[must_use]
    pub fn with_last(mut self, last: Option<&'a Commit>) -> Self {
        self.last = last;
        self
    }

    #[must_use]
    pub fn json(&self) -> Value {
        let pages: Vec<Value> = self
            .pages
            .listed()
            .map(|page| {
                json!({
                    "name": page.name(),
                    "title": PageName::title(page.name()),
                    "path": page.path(),
                    "size": page.size(),
                })
            })
            .collect();
        json!({
            "exists": self.exists,
            "writable": self.permission >= Permission::Write,
            "clone_url": self.clone_url,
            "branch": self.branch,
            "home": self.pages.home(),
            "updated": self.last.map(PageView::change),
            "pages": pages,
        })
    }
}

#[cfg(test)]
mod tests;
