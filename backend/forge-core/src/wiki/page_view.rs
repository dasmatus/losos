//! One page as it is read, with its frame and its history.

use super::{Page, PageName};
use crate::git::Commit;
use alloc::string::String;
use alloc::vec::Vec;
use serde_json::{json, Value};

/// What a page's answer is made from.
#[derive(Debug, Clone)]
pub struct PageView<'a> {
    page: &'a Page,
    /// The wiki's commit the page was read at.
    commit: &'a str,
    text: String,
    /// The page's changes, newest first.
    history: &'a [Commit],
    /// The sidebar's name (its links start from its own folder) and text.
    sidebar: Option<(&'a str, String)>,
    footer: Option<(&'a str, String)>,
}

impl<'a> PageView<'a> {
    /// The page alone, read at `commit`.
    #[must_use]
    pub fn new(page: &'a Page, commit: &'a str, text: String) -> PageView<'a> {
        PageView {
            page,
            commit,
            text,
            history: &[],
            sidebar: None,
            footer: None,
        }
    }

    #[must_use]
    pub fn with_history(mut self, history: &'a [Commit]) -> Self {
        self.history = history;
        self
    }

    #[must_use]
    pub fn with_sidebar(mut self, sidebar: Option<(&'a str, String)>) -> Self {
        self.sidebar = sidebar;
        self
    }

    #[must_use]
    pub fn with_footer(mut self, footer: Option<(&'a str, String)>) -> Self {
        self.footer = footer;
        self
    }

    /// The most changes a page's history lists.
    #[must_use]
    pub fn most_changes() -> usize {
        20
    }

    /// One change of a wiki.
    #[must_use]
    pub fn change(commit: &Commit) -> Value {
        json!({
            "sha": commit.sha(),
            "date": commit.date(),
            "author": commit.author_name(),
            "subject": commit.subject(),
        })
    }

    #[must_use]
    pub fn json(&self) -> Value {
        let history: Vec<Value> = self.history.iter().map(Self::change).collect();
        json!({
            "name": self.page.name(),
            "title": PageName::title(self.page.name()),
            "path": self.page.path(),
            "sha": self.page.oid(),
            "commit": self.commit,
            "text": self.text,
            "updated": history.first(),
            "history": history,
            "sidebar": self.sidebar.as_ref().map(|frame| &frame.1),
            "sidebar_page": self.sidebar.as_ref().map(|frame| frame.0),
            "footer": self.footer.as_ref().map(|frame| &frame.1),
            "footer_page": self.footer.as_ref().map(|frame| frame.0),
        })
    }
}

#[cfg(test)]
mod tests;
