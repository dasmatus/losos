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
    pub exists: bool,
    pub permission: Permission,
    pub clone_url: &'a str,
    pub branch: &'a str,
    pub last: Option<&'a Commit>,
    pub pages: &'a Pages,
}

impl Overview<'_> {
    #[must_use]
    pub fn json(&self) -> Value {
        let pages: Vec<Value> = self
            .pages
            .listed()
            .map(|page| {
                json!({
                    "name": page.name,
                    "title": PageName::title(&page.name),
                    "path": page.path,
                    "size": page.size,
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
