//! Writing every imported workspace's files after `import-git`.

use std::collections::BTreeMap;
use std::path::PathBuf;

use speedrun_core::tree::{flatten_root, FileMap};
use speedrun_core::ObjectId;

use crate::error::Result;
use crate::repo::{
    checkout_tree, checkout_tree_ex, reflink_registry, tree_of_commit, FsStore, Repo,
};

/// Pass 1 checks out the workspace you stand in, whose files then
/// serve as reflink sources; pass 2 writes every other workspace,
/// reflinking identical blobs instead of reassembling their chunks.
pub(crate) fn land_workspaces(
    repo: &Repo,
    store: &mut FsStore,
    jobs: usize,
    heads: &BTreeMap<String, ObjectId>,
    map: &BTreeMap<String, String>,
    prior_heads: &BTreeMap<String, Option<ObjectId>>,
    prior_files: &FileMap,
) -> Result<()> {
    let workspace = |branch: &String| map.get(branch).cloned().unwrap_or_else(|| branch.clone());
    let mut reflink: BTreeMap<ObjectId, PathBuf> = BTreeMap::new();
    for (branch, id) in heads {
        if workspace(branch) == repo.workspace {
            let tree = tree_of_commit(store, *id)?;
            checkout_tree(repo, store, tree, Some(prior_files), jobs)?;
            reflink = reflink_registry(store, &repo.root, tree)?;
        }
    }
    for (branch, id) in heads {
        let ws = workspace(branch);
        if ws == repo.workspace {
            continue;
        }
        let tree = tree_of_commit(store, *id)?;
        let view = repo.workspace_view(&ws)?;
        let previous = match prior_heads.get(&ws).copied().flatten() {
            Some(old) => {
                let old_tree = tree_of_commit(store, old)?;
                Some(flatten_root(store, &old_tree)?)
            }
            None => None,
        };
        checkout_tree_ex(
            &view,
            store,
            tree,
            previous.as_ref(),
            true,
            jobs,
            Some(&reflink),
        )?;
    }
    Ok(())
}
