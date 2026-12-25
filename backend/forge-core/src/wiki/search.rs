//! Searching wikis: the pages whose title or text holds some words.

use super::{PageName, Pages, Site};
use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;
use serde_json::Value;

/// The words looked for, two characters or more.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Search<'a>(&'a str);

impl<'a> Search<'a> {
    /// The most results one search answers with.
    #[must_use]
    pub fn most_hits() -> usize {
        50
    }

    /// What `asked` looks for; `None` for fewer than two characters.
    #[must_use]
    pub fn of(asked: &'a str) -> Option<Search<'a>> {
        let words = asked.trim();
        (words.chars().count() >= 2).then_some(Search(words))
    }

    #[must_use]
    pub fn words(&self) -> &'a str {
        self.0
    }

    /// The pages of one wiki whose title holds the words (any case), then
    /// those of the others with one of `lines`, the `(path, line, text)`
    /// that hold them.
    #[must_use]
    pub fn hits(
        &self,
        site: Site<'_>,
        pages: &Pages,
        lines: &[(String, usize, String)],
    ) -> Vec<Value> {
        let lower = self.0.to_lowercase();
        let mut hits = Vec::new();
        let mut seen = BTreeSet::new();
        for page in pages.listed() {
            if PageName::title(&page.name).to_lowercase().contains(&lower) {
                seen.insert(page.name.as_str());
                hits.push(site.hit(&page.name, None));
            }
        }
        for (path, line, text) in lines {
            let Some(name) = PageName::of_file(path) else {
                continue;
            };
            // One hit per page: its first matching line.
            if !PageName::is_listed(name) || !seen.insert(name) {
                continue;
            }
            hits.push(site.hit(name, Some((*line, Self::snippet(text)))));
            if hits.len() >= Self::most_hits() {
                break;
            }
        }
        hits
    }

    /// A line around a hit, cut to something a list shows.
    fn snippet(line: &str) -> String {
        let line = line.trim();
        let mut out: String = line.chars().take(200).collect();
        if out.len() < line.len() {
            out.push('…');
        }
        out
    }
}

#[cfg(test)]
mod tests;
