//! Writing every imported workspace's files after `import-git`.

use crate::prelude::*;
use std::collections::BTreeMap;
use std::path::PathBuf;

use speedrun_core::tree::FileMap;
use speedrun_core::ObjectId;

use crate::error::Result;
use crate::repo::{FsStore, Repo};

impl Repo {
    /// Pass 1 checks out the workspace you stand in, whose files then
    /// serve as reflink sources; pass 2 writes every other workspace,
    /// reflinking identical blobs instead of reassembling their chunks.
    pub(crate) fn land_workspaces(
        &self,
        store: &mut FsStore,
        jobs: usize,
        heads: &BTreeMap<String, ObjectId>,
        map: &BTreeMap<String, String>,
        prior_heads: &BTreeMap<String, Option<ObjectId>>,
        prior_files: &FileMap,
    ) -> Result<()> {
        let workspace =
            |branch: &String| map.get(branch).cloned().unwrap_or_else(|| branch.clone());
        let mut reflink: BTreeMap<ObjectId, PathBuf> = BTreeMap::new();
        for (branch, id) in heads {
            if workspace(branch) == *self.workspace() {
                let tree = store.commit_of(id)?.tree();
                self.checkout_tree(store, tree, Some(prior_files), jobs)?;
                reflink = store.reflink_registry(self.root(), tree)?;
            }
        }
        for (branch, id) in heads {
            let ws = workspace(branch);
            if ws == *self.workspace() {
                continue;
            }
            let tree = store.commit_of(id)?.tree();
            let view = self.workspace_view(&ws)?;
            let previous = match prior_heads.get(&ws).copied().flatten() {
                Some(old) => {
                    let old_tree = store.commit_of(&old)?.tree();
                    Some(store.flatten_root(&old_tree)?)
                }
                None => None,
            };
            view.checkout_tree_ex(store, tree, previous.as_ref(), true, jobs, Some(&reflink))?;
        }
        Ok(())
    }
}
