//! The pages of one commit of a wiki, and finding one among them.

use super::PageName;
use crate::access::Refusal;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// One page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    pub name: String,
    /// Its file in the wiki's repository.
    pub path: String,
    /// The file's blob.
    pub oid: String,
    pub size: i64,
}

/// What is drawn around every page, as on GitHub.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Frame {
    Sidebar,
    Footer,
}

impl Frame {
    fn name(self) -> &'static str {
        match self {
            Frame::Sidebar => "_Sidebar",
            Frame::Footer => "_Footer",
        }
    }
}

/// Every page of a wiki, by name; none before the first is written.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pages(Vec<Page>);

impl Pages {
    /// The pages among a commit's files, `(path, blob, size)` each.
    #[must_use]
    pub fn among(files: Vec<(String, String, i64)>) -> Pages {
        let mut pages: Vec<Page> = files
            .into_iter()
            .filter_map(|(path, oid, size)| {
                PageName::of_file(&path)
                    .map(ToString::to_string)
                    .map(|name| Page {
                        name,
                        path,
                        oid,
                        size,
                    })
            })
            .collect();
        pages.sort_by_key(|page| page.name.to_lowercase());
        Pages(pages)
    }

    /// The pages a list shows.
    pub fn listed(&self) -> impl Iterator<Item = &Page> {
        self.0.iter().filter(|page| PageName::is_listed(&page.name))
    }

    /// The name of the page called "Home", else of the first one.
    #[must_use]
    pub fn home(&self) -> Option<&str> {
        self.named("home")
            .or_else(|| self.listed().next())
            .map(|page| page.name.as_str())
    }

    /// The page called `name`, whatever its case.
    #[must_use]
    pub fn named(&self, name: &str) -> Option<&Page> {
        self.0
            .iter()
            .find(|page| page.name.eq_ignore_ascii_case(name))
    }

    /// The page an address asks for: the one spelled so, else the one that
    /// differs only in case.
    ///
    /// # Errors
    /// That there is no such page.
    pub fn asked(&self, name: &str) -> Result<&Page, Refusal> {
        self.0
            .iter()
            .find(|page| page.name == name)
            .or_else(|| self.named(name))
            .ok_or_else(|| Refusal::missing("page"))
    }

    /// The nearest `frame` of the page `name`: beside it, else at the top.
    #[must_use]
    pub fn frame(&self, name: &str, frame: Frame) -> Option<&Page> {
        let frame = frame.name();
        name.rsplit_once('/')
            .and_then(|(folder, _)| self.named(&format!("{folder}/{frame}")))
            .or_else(|| self.named(frame))
    }
}

#[cfg(test)]
mod tests;
