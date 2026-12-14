//! Creating a repository and finding one a remote names.

use super::*;
use crate::error::{Fail, Result};
use std::fs;
use std::path::{Path, PathBuf};
use tracing::info;

/// Create the common-dir skeleton at `common` (idempotent).
pub fn init_common(common: &Path) -> Result<()> {
    fs::create_dir_all(common.join("objects"))?;
    fs::create_dir_all(common.join("refs/workspaces"))?;
    fs::create_dir_all(common.join("workspaces/main"))?;
    Ok(())
}

pub fn init_at(path: &Path) -> Result<Repo> {
    let marker = path.join(".speedrun");
    if marker.is_file() {
        return Err(Fail::new(
            "speedrun::linked-workspace",
            format!("{} is a linked workspace", path.display()),
        ));
    }
    if marker.is_dir() {
        info!(path = %path.display(), "repository already initialised");
        out!("already a speedrun repository: {}", path.display());
    } else {
        init_common(&marker)?;
        out!("initialised speedrun repository in {}", path.display());
    }
    Ok(Repo {
        root: path.to_path_buf(),
        main_root: path.to_path_buf(),
        common: marker,
        workspace: "main".to_string(),
        is_main: true,
    })
}

/// `path` as a bare common dir if it already is one, as a repo root,
/// or as a linked workspace; `None` if it is none of those.
pub fn resolve_remote(path: &Path) -> Option<PathBuf> {
    if path.join("objects").is_dir() {
        return Some(path.to_path_buf());
    }
    let dot = path.join(".speedrun");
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
