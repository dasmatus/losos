//! Creating a repository and finding one a remote names.

use super::Repo;
use crate::error::{Fail, Result};
use std::fs;
use std::path::PathBuf;
use tracing::info;

pub(crate) trait RepoInit {
    /// Create the common-dir skeleton at `common` (idempotent).
    fn init_common(&self) -> Result<()>;

    fn init_at(&self) -> Result<Repo>;

    /// `path` as a bare common dir if it already is one, as a repo root,
    /// or as a linked workspace; `None` if it is none of those.
    fn resolve_remote(&self) -> Option<PathBuf>;
}

impl RepoInit for std::path::Path {
    fn init_common(&self) -> Result<()> {
        fs::create_dir_all(self.join("objects"))?;
        fs::create_dir_all(self.join("refs/workspaces"))?;
        fs::create_dir_all(self.join("workspaces/main"))?;
        Ok(())
    }

    fn init_at(&self) -> Result<Repo> {
        let marker = self.join(".speedrun");
        if marker.is_file() {
            return Err(Fail::new(
                "speedrun::linked-workspace",
                format!("{} is a linked workspace", self.display()),
            ));
        }
        if marker.is_dir() {
            info!(self = %self.display(), "repository already initialised");
            out!("already a speedrun repository: {}", self.display());
        } else {
            marker.init_common()?;
            out!("initialised speedrun repository in {}", self.display());
        }
        Ok(Repo::build()
            .root(self.to_path_buf())
            .main_root(self.to_path_buf())
            .common(marker)
            .workspace("main".to_string())
            .is_main(true)
            .done())
    }

    fn resolve_remote(&self) -> Option<PathBuf> {
        if self.join("objects").is_dir() {
            return Some(self.to_path_buf());
        }
        let dot = self.join(".speedrun");
        if dot.is_dir() {
            return Some(dot);
        }
        if dot.is_file() {
            if let Ok(text) = fs::read_to_string(&dot) {
                for line in text.lines() {
                    if let Some(v) = line.strip_prefix("speedrun-dir:") {
                        return Some(PathBuf::from(v.trim()));
                    }
                }
            }
        }
        None
    }
}
