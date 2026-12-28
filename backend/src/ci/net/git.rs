//! LosOS Repos as Mesh CI reads it: a repository's facts and a commit's
//! files, over the forge's internal socket.

use super::{Forge, RepoInfo, Unix};
use losos_ci_core::dispatch::Cap;
use losos_ci_core::edge::ForgePath;
use std::path::PathBuf;
use std::time::Duration;

/// LosOS Repos at its internal socket.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub struct Git {
    socket: PathBuf,
}

impl Forge for Git {
    fn info(&self, owner: &str, repo: &str, user: &str, git_ref: &str) -> anyhow::Result<RepoInfo> {
        let path = ForgePath::info(owner, repo, user, git_ref);
        let (code, body) = Unix::unix_http(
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
        let path = ForgePath::archive(owner, repo, sha);
        let (code, body) = Unix::unix_http(
            &self.socket,
            "GET",
            &path,
            None,
            &[],
            Cap::ArchiveBytes.get(),
            Duration::from_secs(120),
        )?;
        if code != 200 {
            anyhow::bail!("LosOS Repos answered {code} for the commit's files");
        }
        Ok(body)
    }
}
