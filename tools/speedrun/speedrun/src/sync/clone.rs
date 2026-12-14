//! `speedrun clone`: every workspace of a remote, objects shared once.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use speedrun_core::hash::ObjectId;
use speedrun_core::sync::plan_transfer_multi;
use tracing::info;

use super::transfer::{copy_plan, ref_in, set_ref_in};
use crate::error::{Fail, Result};
use crate::repo::{
    checkout_tree, checkout_tree_ex, init_common, reflink_registry, resolve_remote, tree_of_commit,
    FsStore, Repo,
};

pub fn clone(src_path: &Path, dst: &Path, jobs: usize) -> Result<()> {
    let Some(common) = resolve_remote(src_path) else {
        return Err(Fail::new(
            "speedrun::no-remote",
            format!("{} is not a speedrun remote", src_path.display()),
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
    init_common(&local_common)?;
    let mut remote = FsStore::new(&common);
    // The destination was just made and clone refused a non-empty
    // one: provably empty, no scan to seed from.
    let mut local = FsStore::new_known_empty(&local_common);

    // One multi-root plan over all heads, one parallel copy, then
    // every ref — instead of a store scan and a full re-traversal per
    // workspace.
    let heads = remote_heads(&common);
    let head_ids: Vec<ObjectId> = heads.iter().map(|(_, h)| *h).collect();
    let plan = plan_transfer_multi(&mut remote, &head_ids, &BTreeSet::new())?;
    let empty = Some(Arc::new(HashSet::new()));
    let bytes = copy_plan(&remote, &local, &plan, jobs, empty.as_ref())?;
    for (name, head) in &heads {
        set_ref_in(&local_common, name, *head)?;
    }
    land(dst, &mut local, &heads, jobs)?;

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

/// Every workspace the remote has a head for, by name.
fn remote_heads(common: &Path) -> Vec<(String, ObjectId)> {
    let mut names: BTreeSet<String> = BTreeSet::new();
    if let Ok(rd) = fs::read_dir(common.join("refs/workspaces")) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if !name.ends_with(".tmp") {
                names.insert(name);
            }
        }
    }
    names
        .into_iter()
        .filter_map(|name| ref_in(common, &name).map(|head| (name, head)))
        .collect()
}

/// Check out `main` (or the first workspace, as `main`), then every
/// other workspace, reflinking identical files from the first.
fn land(dst: &Path, local: &mut FsStore, heads: &[(String, ObjectId)], jobs: usize) -> Result<()> {
    let repo = Repo {
        root: dst.to_path_buf(),
        main_root: dst.to_path_buf(),
        common: dst.join(".speedrun"),
        workspace: "main".to_string(),
        is_main: true,
    };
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
        let tree = tree_of_commit(local, head)?;
        checkout_tree(&repo, local, tree, None, jobs)?;
        reflink = reflink_registry(local, &repo.root, tree)?;
    }
    for (name, head) in heads.iter().filter(|(n, _)| n != "main") {
        let view = repo.workspace_view(name)?;
        let tree = tree_of_commit(local, *head)?;
        checkout_tree_ex(&view, local, tree, None, true, jobs, Some(&reflink))?;
    }
    Ok(())
}
