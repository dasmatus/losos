//! The paths of GitHub's API that an import reads, and Forgejo's like them.

use crate::import::{Asked, Site, Source};
use alloc::format;
use alloc::string::String;

/// One question about a repository.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page<'a> {
    /// Issues; GitHub lists pull requests among them.
    Issues(usize),
    Pulls(usize),
    Comments(usize),
    /// Every line comment of the repository. Forgejo has no such list.
    LineComments(usize),
    Reviews(i64, usize),
    /// The line comments of a review, which only Forgejo is asked for.
    Written(i64, i64),
    CheckRuns(&'a str, usize),
    Statuses(&'a str),
}

impl Page<'_> {
    /// How many entries a page has at most.
    #[must_use]
    pub const fn length() -> usize {
        100
    }

    /// The number at the end of an address like `.../issues/12`.
    #[must_use]
    pub fn number_in(url: &str) -> Option<i64> {
        let digits = url.rsplit('/').next()?.split(['#', '?']).next()?;
        digits.parse().ok()
    }
}

impl Asked for Page<'_> {
    fn path(&self, source: &Source) -> String {
        let (size, oldest) = match source.site() {
            Site::Forgejo => ("limit=50", "state=all&type=issues&sort=oldest"),
            _ => ("per_page=100", "state=all&sort=created&direction=asc"),
        };
        let rest = match *self {
            Page::Issues(page) => format!("issues?{oldest}&{size}&page={page}"),
            Page::Pulls(page) => format!("pulls?{oldest}&{size}&page={page}"),
            Page::Comments(page) => {
                format!("issues/comments?sort=created&direction=asc&{size}&page={page}")
            }
            Page::LineComments(page) => {
                format!("pulls/comments?sort=created&direction=asc&{size}&page={page}")
            }
            Page::Reviews(number, page) => format!("pulls/{number}/reviews?{size}&page={page}"),
            Page::Written(number, review) => format!("pulls/{number}/reviews/{review}/comments"),
            Page::CheckRuns(commit, page) => {
                format!("commits/{commit}/check-runs?{size}&page={page}")
            }
            Page::Statuses(commit) => format!("commits/{commit}/status?{size}&page=1"),
        };
        format!("/repos/{}/{rest}", source.path())
    }
}

#[cfg(test)]
mod tests;
