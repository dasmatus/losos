//! Where `speedrun clone` and `sync` point: a path or a server.

use std::path::{Path, PathBuf};

use crate::error::Result;
use crate::prelude::*;
use crate::repo::{FsStore, Repo};

use super::remote::Remote;

/// A store on disk or a speedrun server's address.
pub(crate) enum Target {
    Path(PathBuf),
    Url(String),
}

impl Target {
    pub(crate) fn parse(text: &str) -> Target {
        if text.starts_with("https://") || text.starts_with("http://") {
            Target::Url(text.to_string())
        } else {
            Target::Path(PathBuf::from(text))
        }
    }

    pub(crate) fn push(&self, repo: &Repo, store: &mut FsStore, jobs: usize) -> Result<()> {
        match self {
            Target::Path(path) => repo.push(store, jobs, path),
            Target::Url(url) => Remote::new(url).push(repo, store, jobs),
        }
    }

    pub(crate) fn pull(&self, repo: &Repo, store: &mut FsStore, jobs: usize) -> Result<()> {
        match self {
            Target::Path(path) => repo.pull(store, jobs, path),
            Target::Url(url) => Remote::new(url).pull(repo, store, jobs),
        }
    }

    pub(crate) fn clone_into(&self, dst: &Path, jobs: usize) -> Result<()> {
        match self {
            Target::Path(path) => path.clone_repo(dst, jobs),
            Target::Url(url) => Remote::new(url).clone_into(dst, jobs),
        }
    }
}
