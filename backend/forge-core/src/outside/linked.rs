//! A picture's address on another site, as somebody wrote it down.

use crate::paths::{CommitId, RepoPath};
use alloc::string::String;
use alloc::vec::Vec;

/// Such an address.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Linked<'a>(&'a str);

impl<'a> Linked<'a> {
    /// `None` for anything but an http(s) address of a sensible length.
    #[must_use]
    pub fn parse(url: &'a str) -> Option<Linked<'a>> {
        let scheme = ["https://", "http://"];
        let whole = scheme.iter().any(|start| url.starts_with(start))
            && url.len() <= Self::longest()
            && !url.contains(|letter: char| letter.is_whitespace() || letter.is_control());
        whole.then_some(Linked(url))
    }

    /// The longest address that is read, in bytes.
    #[must_use]
    pub const fn longest() -> usize {
        2048
    }

    #[must_use]
    pub fn url(&self) -> &'a str {
        self.0
    }

    /// Whether `text` has the address in it, written as it is or as HTML
    /// writes it. The box reads only what somebody put on the page, so
    /// nobody can send it wherever they like.
    #[must_use]
    pub fn is_in(&self, text: &str) -> bool {
        text.contains(self.0) || text.contains(&self.0.replace('&', "&amp;"))
    }

    /// The file it names, for an address on GitHub.
    #[must_use]
    pub fn on_github(&self) -> Option<GithubFile> {
        GithubFile::parse(self.0)
    }
}

/// A file of a commit on GitHub. A repository on the box that has the
/// commit has the file too.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct GithubFile {
    /// The commit's id, or the start of it.
    commit: String,
    path: String,
}

impl GithubFile {
    /// From `raw.githubusercontent.com/<owner>/<name>/<commit>/<path>`, or
    /// `github.com` with `raw` or `blob` before the commit. A branch may
    /// have moved since, so only a commit counts.
    fn parse(url: &str) -> Option<GithubFile> {
        let rest = url.split(['?', '#']).next()?.strip_prefix("https://")?;
        let (host, rest) = rest.split_once('/')?;
        let mut parts = rest.splitn(3, '/').skip(2);
        let mut rest = parts.next()?;
        if host == "github.com" {
            rest = ["raw/", "blob/"]
                .iter()
                .find_map(|kind| rest.strip_prefix(kind))?;
        } else if host != "raw.githubusercontent.com" {
            return None;
        }
        let (commit, path) = rest.split_once('/')?;
        CommitId::is_start(commit).then_some(())?;
        Some(GithubFile {
            commit: commit.to_ascii_lowercase(),
            path: RepoPath::clean(&Self::decoded(path)?)?,
        })
    }

    /// `%20` and its like turned back into what they stand for.
    fn decoded(path: &str) -> Option<String> {
        let mut out = Vec::with_capacity(path.len());
        let mut rest = path.as_bytes();
        while let Some((first, after)) = rest.split_first() {
            if *first == b'%' {
                let digits = core::str::from_utf8(after.get(..2)?).ok()?;
                out.push(u8::from_str_radix(digits, 16).ok()?);
                rest = after.get(2..)?;
            } else {
                out.push(*first);
                rest = after;
            }
        }
        String::from_utf8(out).ok()
    }
}

#[cfg(test)]
mod tests;
