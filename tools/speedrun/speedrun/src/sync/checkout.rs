//! Checking out a clone whose objects and workspace refs are in place.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use speedrun_core::hash::ObjectId;

use crate::error::Result;
use crate::repo::{
    checkout_tree, checkout_tree_ex, reflink_registry, tree_of_commit, FsStore, Repo,
};

/// A fresh clone at `dst`: `main` there, every other workspace
/// linked beside it.
pub struct FreshClone<'a> {
    pub dst: &'a Path,
    pub jobs: usize,
}

impl FreshClone<'_> {
    pub fn check_out(&self, local: &mut FsStore, heads: &[(String, ObjectId)]) -> Result<()> {
        let repo = Repo {
            root: self.dst.to_path_buf(),
            main_root: self.dst.to_path_buf(),
            common: self.dst.join(".speedrun"),
            workspace: "main".to_string(),
            is_main: true,
        };
        let main_head = heads
            .iter()
            .find(|(n, _)| n == "main")
            .or_else(|| heads.first())
            .map(|(_, h)| *h);
        let mut reflink: BTreeMap<ObjectId, PathBuf> = BTreeMap::new();
        if let Some(head) = main_head {
            if !heads.iter().any(|(n, _)| n == "main") {
                repo.set_workspace_head("main", head)?;
            }
            let tree = tree_of_commit(local, head)?;
            checkout_tree(&repo, local, tree, None, self.jobs)?;
            reflink = reflink_registry(local, &repo.root, tree)?;
        }
        for (name, head) in heads {
            if name == "main" {
                continue;
            }
            let root = repo.worktree_root(name);
            fs::create_dir_all(&root)?;
            let pointer = format!(
                "speedrun-dir: {}\nworkspace: {}\n",
                repo.common.display(),
                name
            );
            fs::write(root.join(".speedrun"), pointer)?;
            let view = Repo {
                root: root.clone(),
                main_root: repo.main_root.clone(),
                common: repo.common.clone(),
                workspace: name.clone(),
                is_main: false,
            };
            let tree = tree_of_commit(local, *head)?;
            checkout_tree_ex(&view, local, tree, None, true, self.jobs, Some(&reflink))?;
        }
        Ok(())
    }
}
