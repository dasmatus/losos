//! LosOS Repos as Mesh CI reads it: a repository's facts and a commit's
//! files, over the forge's internal socket.

use super::{unix_http, Forge, RepoInfo};
use std::path::PathBuf;
use std::time::Duration;

/// LosOS Repos at its internal socket.
pub struct Git {
    pub socket: PathBuf,
}

impl Git {
    /// One path segment, percent-encoded.
    fn segment(part: &str) -> String {
        percent_encoding::utf8_percent_encode(part, percent_encoding::NON_ALPHANUMERIC).to_string()
    }
}

impl Forge for Git {
    fn info(&self, owner: &str, repo: &str, user: &str, git_ref: &str) -> anyhow::Result<RepoInfo> {
        let path = format!(
            "/internal/repos/{}/{}/info?user={}&ref={}",
            Self::segment(owner),
            Self::segment(repo),
            Self::segment(user),
            Self::segment(git_ref)
        );
        let (code, body) = unix_http(
            &self.socket,
            "GET",
            &path,
            None,
            &[],
            64 * 1024,
            Duration::from_secs(30),
        )?;
        if code == 404 {
            anyhow::bail!("there is no repository {owner}/{repo}");
        }
        if code != 200 {
            anyhow::bail!("LosOS Repos answered {code} about {owner}/{repo}");
        }
        Ok(serde_json::from_slice(&body)?)
    }

    fn archive(&self, owner: &str, repo: &str, sha: &str) -> anyhow::Result<Vec<u8>> {
        let path = format!(
            "/internal/repos/{}/{}/archive/{}",
            Self::segment(owner),
            Self::segment(repo),
            Self::segment(sha)
        );
        let (code, body) = unix_http(
            &self.socket,
            "GET",
            &path,
            None,
            &[],
            crate::ci::MAX_ARCHIVE_BYTES as u64,
            Duration::from_secs(120),
        )?;
        if code != 200 {
            anyhow::bail!("LosOS Repos answered {code} for the commit's files");
        }
        Ok(body)
    }
}
