//! The account the reviews are posted as.

use alloc::format;
use alloc::string::String;

/// LosOS Reviewer as the pages and the Checks box show it.
pub struct Bot;

impl Bot {
    /// The bot account's login.
    #[must_use]
    pub fn login() -> &'static str {
        "losos-reviewer"
    }

    #[must_use]
    pub fn name() -> &'static str {
        "LosOS Reviewer"
    }

    /// The commit status context the Checks box shows.
    #[must_use]
    pub fn status_context() -> &'static str {
        "LosOS Reviewer"
    }

    /// The page of a pull request's changed files, where the comments are.
    #[must_use]
    pub fn files_page(owner: &str, repo: &str, number: i64) -> String {
        format!("/repos/{owner}/{repo}/pulls/{number}/files")
    }
}
