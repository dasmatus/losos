//! The paths of GitHub's API that an import reads.

use super::Source;
use alloc::format;
use alloc::string::String;

/// One question about a repository.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page<'a> {
    About,
    Labels(usize),
    /// Issues and pull requests alike, as GitHub lists them.
    Issues(usize),
    Pulls(usize),
    Comments(usize),
    LineComments(usize),
    Reviews(i64),
    CheckRuns(&'a str, usize),
    Statuses(&'a str),
}

impl Page<'_> {
    /// How many entries a page has at most.
    #[must_use]
    pub const fn length() -> usize {
        100
    }

    #[must_use]
    pub fn path(self, source: &Source) -> String {
        let list =
            |what: &str, page: usize| format!("/{what}per_page={}&page={page}", Self::length());
        let rest = match self {
            Page::About => String::new(),
            Page::Labels(page) => list("labels?", page),
            Page::Issues(page) => list("issues?state=all&sort=created&direction=asc&", page),
            Page::Pulls(page) => list("pulls?state=all&sort=created&direction=asc&", page),
            Page::Comments(page) => list("issues/comments?sort=created&direction=asc&", page),
            Page::LineComments(page) => list("pulls/comments?sort=created&direction=asc&", page),
            Page::Reviews(number) => list(&format!("pulls/{number}/reviews?"), 1),
            Page::CheckRuns(commit, page) => list(&format!("commits/{commit}/check-runs?"), page),
            Page::Statuses(commit) => list(&format!("commits/{commit}/status?"), 1),
        };
        format!("/repos/{}/{}{rest}", source.owner(), source.name())
    }

    /// The number at the end of an address like `.../issues/12`.
    #[must_use]
    pub fn number_in(url: &str) -> Option<i64> {
        let digits = url.rsplit('/').next()?.split(['#', '?']).next()?;
        digits.parse().ok()
    }
}
