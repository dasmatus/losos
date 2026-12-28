//! `speedrun clone`: every workspace of a remote, objects shared once.

use crate::prelude::*;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use speedrun_core::hash::ObjectId;
use tracing::info;

use crate::error::{Fail, Result};
use crate::repo::{FsStore, Repo};

pub(crate) trait CloneRepo {
    fn clone_repo(&self, dst: &Path, jobs: usize) -> Result<()>;

    /// Every workspace the remote has a head for, by name.
    fn remote_heads(&self) -> Vec<(String, ObjectId)>;

    /// Check out `main` (or the first workspace, as `main`), then every
    /// other workspace, reflinking identical files from the first.
    fn land_clone(
        &self,
        local: &mut FsStore,
        heads: &[(String, ObjectId)],
        jobs: usize,
    ) -> Result<()>;
}

impl CloneRepo for std::path::Path {
    fn clone_repo(&self, dst: &Path, jobs: usize) -> Result<()> {
        let Some(common) = self.resolve_remote() else {
            return Err(Fail::new(
                "speedrun::no-remote",
                format!("{} is not a speedrun remote", self.display()),
            ));
        };
        if fs::read_dir(dst).is_ok_and(|mut d| d.next().is_some()) {
            return Err(Fail::new(
                "speedrun::destination-exists",
                format!("destination {} is not empty", dst.display()),
            ));
        }
        let local_common = dst.join(".speedrun");
        fs::create_dir_all(dst)?;
        local_common.init_common()?;
        let mut remote = FsStore::new(&common);
        // The destination was just made and clone refused a non-empty
        // one: provably empty, no scan to seed from.
        let mut local = FsStore::new_known_empty(&local_common);

        // One multi-root plan over all heads, one parallel copy, then
        // every ref — instead of a store scan and a full re-traversal per
        // workspace.
        let heads = common.remote_heads();
        let head_ids: Vec<ObjectId> = heads.iter().map(|(_, h)| *h).collect();
        let plan = remote.plan_transfer_multi(&head_ids, &BTreeSet::new())?;
        let empty = Some(Arc::new(HashSet::new()));
        let bytes = remote.copy_plan(&local, &plan, jobs, empty.as_ref())?;
        for (name, head) in &heads {
            local_common.set_ref_in(name, *head)?;
        }
        dst.land_clone(&mut local, &heads, jobs)?;

        info!(objects = plan.len(), bytes, "clone");
        out!(
            "cloned {} object(s), {} byte(s), {} workspace(s) into {}",
            plan.len(),
            bytes,
            heads.len(),
            dst.display()
        );
        Ok(())
    }

    fn remote_heads(&self) -> Vec<(String, ObjectId)> {
        let mut names: BTreeSet<String> = BTreeSet::new();
        if let Ok(rd) = fs::read_dir(self.join("refs/workspaces")) {
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().into_owned();
                if std::path::Path::new(&name).extension() != Some("tmp".as_ref()) {
                    names.insert(name);
                }
            }
        }
        names
            .into_iter()
            .filter_map(|name| self.ref_in(&name).map(|head| (name, head)))
            .collect()
    }

    fn land_clone(
        &self,
        local: &mut FsStore,
        heads: &[(String, ObjectId)],
        jobs: usize,
    ) -> Result<()> {
        let repo = Repo::build()
            .root(self.to_path_buf())
            .main_root(self.to_path_buf())
            .common(self.join(".speedrun"))
            .workspace("main".to_string())
            .is_main(true)
            .done();
        let has_main = heads.iter().any(|(n, _)| n == "main");
        let main_head = heads
            .iter()
            .find(|(n, _)| n == "main")
            .or_else(|| heads.first())
            .map(|(_, h)| *h);
        let mut reflink: BTreeMap<ObjectId, PathBuf> = BTreeMap::new();
        if let Some(head) = main_head {
            if !has_main {
                repo.set_workspace_head("main", head)?;
            }
            let tree = local.commit_of(&head)?.tree();
            repo.checkout_tree(local, tree, None, jobs)?;
            reflink = local.reflink_registry(repo.root(), tree)?;
        }
        for (name, head) in heads.iter().filter(|(n, _)| n != "main") {
            let view = repo.workspace_view(name)?;
            let tree = local.commit_of(head)?.tree();
            view.checkout_tree_ex(local, tree, None, true, jobs, Some(&reflink))?;
        }
        Ok(())
    }
}
