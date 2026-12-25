//! The repository handle: where its parts live on disk.

use super::FsStore;
use crate::error::{Fail, Result};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(losos_fields::Fields)]
#[fields(get, build)]
pub(crate) struct Repo {
    /// The current workspace's worktree root.
    root: PathBuf,
    /// The main repository root (parent of the common dir).
    main_root: PathBuf,
    /// The `.speedrun` common dir holding the shared store.
    common: PathBuf,
    workspace: String,
    is_main: bool,
}

// Finding a repository and the paths of its parts.
impl Repo {
    pub(crate) fn discover(start: &Path) -> Result<Repo> {
        let start = if start.is_absolute() {
            start.to_path_buf()
        } else {
            std::env::current_dir()?.join(start)
        };
        let mut dir: Option<&Path> = Some(&start);
        while let Some(d) = dir {
            let cand = d.join(".speedrun");
            // One stat per level: is_dir()/is_file() would each stat.
            let meta = fs::metadata(&cand).ok();
            if meta.as_ref().is_some_and(std::fs::Metadata::is_dir) {
                return Ok(Repo {
                    root: d.to_path_buf(),
                    main_root: d.to_path_buf(),
                    common: cand,
                    workspace: "main".to_string(),
                    is_main: true,
                });
            }
            if meta.as_ref().is_some_and(std::fs::Metadata::is_file) {
                let text = fs::read_to_string(&cand)?;
                let (mut common, mut ws) = (None, None);
                for line in text.lines() {
                    if let Some(v) = line.strip_prefix("speedrun-dir:") {
                        common = Some(PathBuf::from(v.trim()));
                    } else if let Some(v) = line.strip_prefix("workspace:") {
                        ws = Some(v.trim().to_string());
                    }
                }
                let (Some(common), Some(ws)) = (common, ws) else {
                    return Err(Fail::new(
                        "speedrun::bad-pointer",
                        format!("{} does not name a speedrun dir", cand.display()),
                    ));
                };
                let main_root = common.parent().unwrap_or(&common).to_path_buf();
                return Ok(Repo {
                    root: d.to_path_buf(),
                    main_root,
                    common,
                    workspace: ws,
                    is_main: false,
                });
            }
            dir = d.parent();
        }
        Err(Fail::not_a_repo())
    }

    pub(crate) fn store(&self) -> FsStore {
        FsStore::new(&self.common)
    }

    pub(crate) fn meta_dir(&self, workspace: &str) -> PathBuf {
        self.common.join("workspaces").join(workspace)
    }

    pub(crate) fn ref_path(&self, workspace: &str) -> PathBuf {
        self.common.join("refs/workspaces").join(workspace)
    }

    pub(crate) fn worktree_root(&self, name: &str) -> PathBuf {
        if name == "main" {
            self.main_root.clone()
        } else {
            self.main_root.join(".workspaces").join(name)
        }
    }

    /// The workspace `name` as a repository of its own, its folder
    /// and `.speedrun` pointer file made if missing.
    pub(crate) fn workspace_view(&self, name: &str) -> Result<Repo> {
        let root = self.worktree_root(name);
        if !root.exists() {
            fs::create_dir_all(&root)?;
            let common = self.common.display();
            fs::write(
                root.join(".speedrun"),
                format!("speedrun-dir: {common}\nworkspace: {name}\n"),
            )?;
        }
        Ok(Repo {
            root,
            main_root: self.main_root.clone(),
            common: self.common.clone(),
            workspace: name.to_string(),
            is_main: false,
        })
    }

    pub(crate) fn author(&self) -> String {
        if let Ok(a) = std::env::var("SPEEDRUN_AUTHOR") {
            if !a.is_empty() {
                return a;
            }
        }
        if let Ok(text) = fs::read_to_string(self.common.join("config")) {
            for line in text.lines() {
                if let Some(v) = line.strip_prefix("author=") {
                    return v.trim().to_string();
                }
            }
        }
        match std::env::var("USER") {
            Ok(u) if !u.is_empty() => format!("{u} <{u}@localhost>"),
            _ => "speedrun <speedrun@localhost>".to_string(),
        }
    }
}
