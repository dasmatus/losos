//! Where `speedrun clone` and `sync` point: a path or a server.

use std::path::{Path, PathBuf};

use crate::error::Result;
use crate::repo::{FsStore, Repo};

use super::remote::Remote;

/// A store on disk or a speedrun server's address.
pub enum Target {
    Path(PathBuf),
    Url(String),
}

impl Target {
    pub fn parse(text: &str) -> Target {
        if text.starts_with("https://") || text.starts_with("http://") {
            Target::Url(text.to_string())
        } else {
            Target::Path(PathBuf::from(text))
        }
    }

    pub fn push(&self, repo: &Repo, store: &mut FsStore, jobs: usize) -> Result<()> {
        match self {
            Target::Path(path) => crate::sync::push(repo, store, jobs, path),
            Target::Url(url) => Remote::new(url).push(repo, store, jobs),
        }
    }

    pub fn pull(&self, repo: &Repo, store: &mut FsStore, jobs: usize) -> Result<()> {
        match self {
            Target::Path(path) => crate::sync::pull(repo, store, jobs, path),
            Target::Url(url) => Remote::new(url).pull(repo, store, jobs),
        }
    }

    pub fn clone_into(&self, dst: &Path, jobs: usize) -> Result<()> {
        match self {
            Target::Path(path) => crate::sync::clone(path, dst, jobs),
            Target::Url(url) => Remote::new(url).clone_into(dst, jobs),
        }
    }
}
