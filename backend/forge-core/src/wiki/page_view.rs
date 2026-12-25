//! One page as it is read, with its frame and its history.

use super::{Page, PageName};
use crate::git::Commit;
use alloc::string::String;
use alloc::vec::Vec;
use serde_json::{json, Value};

/// What a page's answer is made from.
#[derive(Debug, Clone)]
pub struct PageView<'a> {
    pub page: &'a Page,
    /// The wiki's commit the page was read at.
    pub commit: &'a str,
    pub text: String,
    /// The page's changes, newest first.
    pub history: &'a [Commit],
    /// The sidebar's name (its links start from its own folder) and text.
    pub sidebar: Option<(&'a str, String)>,
    pub footer: Option<(&'a str, String)>,
}

impl PageView<'_> {
    /// The most changes a page's history lists.
    #[must_use]
    pub fn most_changes() -> usize {
        20
    }

    /// One change of a wiki.
    #[must_use]
    pub fn change(commit: &Commit) -> Value {
        json!({
            "sha": commit.sha,
            "date": commit.date,
            "author": commit.author_name,
            "subject": commit.subject,
        })
    }

    #[must_use]
    pub fn json(&self) -> Value {
        let history: Vec<Value> = self.history.iter().map(Self::change).collect();
        json!({
            "name": self.page.name,
            "title": PageName::title(&self.page.name),
            "path": self.page.path,
            "sha": self.page.oid,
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
