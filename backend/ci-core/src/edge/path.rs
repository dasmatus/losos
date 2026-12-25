//! Where a request goes: the registrar in reach, and LosOS Repos's paths.

use alloc::format;
use alloc::string::{String, ToString};
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};

/// The address of the edge's registrar.
pub struct EdgeUrl;

impl EdgeUrl {
    /// lososd's choice, from the text of its path file, else the configured
    /// registrar. `None` when that is no web address.
    #[must_use]
    pub fn choose(path_file: Option<&str>, configured: &str) -> Option<String> {
        let chosen = path_file.and_then(|text| {
            text.lines()
                .find_map(|line| line.strip_prefix("LOSOS_EDGE_PATH_URL="))
        });
        let url = chosen.unwrap_or(configured).trim().trim_end_matches('/');
        (url.starts_with("https://") || url.starts_with("http://")).then(|| url.to_string())
    }
}

/// LosOS Repos's internal paths about one repository.
pub struct ForgePath;

impl ForgePath {
    /// One path segment, percent-encoded.
    fn segment(part: &str) -> String {
        utf8_percent_encode(part, NON_ALPHANUMERIC).to_string()
    }

    /// What `user` may do with the repository, and what `git_ref` is.
    #[must_use]
    pub fn info(owner: &str, repo: &str, user: &str, git_ref: &str) -> String {
        format!(
            "/internal/repos/{}/{}/info?user={}&ref={}",
            Self::segment(owner),
            Self::segment(repo),
            Self::segment(user),
            Self::segment(git_ref)
        )
    }

    /// The files of the commit `sha`.
    #[must_use]
    pub fn archive(owner: &str, repo: &str, sha: &str) -> String {
        format!(
            "/internal/repos/{}/{}/archive/{}",
            Self::segment(owner),
            Self::segment(repo),
            Self::segment(sha)
        )
    }
}
