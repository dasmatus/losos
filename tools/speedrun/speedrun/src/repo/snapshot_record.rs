//! Recording a snapshot: gitlinks kept, trees stored, the message.

use super::{
    ApplyChanges, ChangedPaths, FileMapTree, FileOps, FlattenTree, FsStore, Mode, Objects,
    PendingMerge, Repo, Snapshot, StatEntry,
};
use crate::error::{Fail, Result};
use speedrun_core::hash::ObjectId;
use speedrun_core::object::{Commit, Object};
use speedrun_core::store::Store;
use speedrun_core::tree::{FileMap, PathChange};
use std::collections::BTreeMap;

impl Repo {
    /// Preserve gitlink entries from the head tree: a submodule checks out
    /// as an empty dir or a nested repo, neither of which the scan
    /// represents as files. Without this the next snapshot would silently
    /// delete the submodule (and export would lose it). Only called when
    /// .gitmodules declares submodules.
    pub(crate) fn reattach_gitlinks(
        &self,
        store: &mut FsStore,
        head: ObjectId,
        head_files: Option<&FileMap>,
        files: &mut FileMap,
        gitlink_dirs: &[String],
    ) -> Result<()> {
        let flattened;
        let head_files = if let Some(m) = head_files {
            m
        } else {
            let tree = store.commit_of(&head)?.tree();
            flattened = store.flatten_root(&tree)?;
            &flattened
        };
        for (path, entry) in head_files {
            if entry.0 != Mode::Gitlink {
                continue;
            }
            let dest = self.root().join(path);
            let scanned_under = files
                .keys()
                .any(|k| k == path || k.starts_with(&format!("{path}/")));
            if (gitlink_dirs.iter().any(|d| d == path) || (dest.is_dir() && !scanned_under))
                && !files.contains_key(path)
            {
                files.insert(path.clone(), *entry);
            }
        }
        Ok(())
    }

    pub(crate) fn snapshot_message(
        &self,
        parents: &[ObjectId],
        pending: Option<&PendingMerge>,
    ) -> String {
        if let Some(p) = pending {
            format!("speedrun: merge {}", p.label())
        } else if parents.is_empty() {
            format!(
                "speedrun: initial snapshot of workspace '{}'",
                self.workspace()
            )
        } else {
            format!(
                "speedrun: auto-snapshot of workspace '{}' at {}",
                self.workspace(),
                crate::repo::UnixSecs::now().format()
            )
        }
    }
}

impl FsStore {
    /// Before a snapshot is recorded: the blobs the stat cache vouched for
    /// must actually be in the store (a gc could have taken one), and the
    /// tree objects computed purely go in. A cache recorded for the head's
    /// tree vouches only for blobs the head reaches, which gc keeps, and the
    /// files that missed it were just stored: then `vouched` is None.
    pub(crate) fn store_trees(
        &mut self,
        vouched: Option<&FileMap>,
        tree_objects: &[(ObjectId, Object)],
    ) -> Result<()> {
        for (_, blob) in vouched.into_iter().flat_map(|m| m.values()) {
            if !self.has(blob)? {
                return Err(Fail::new(
                    "speedrun::missing-blob",
                    format!("blob {} referenced by the stat cache is not in the store", blob.to_hex()),
                )
                .help("delete .speedrun/workspaces/*/stat-cache and run status again to re-hash, or restore the object with `speedrun sync pull`"));
            }
        }
        for (id, obj) in tree_objects {
            self.put_known(*id, obj)?;
        }
        Ok(())
    }

    /// The changes of this snapshot vs its first parent, computed on
    /// demand (status/diff/check only).
    pub(crate) fn snapshot_changes(&mut self, snap: &Snapshot) -> Result<Vec<PathChange>> {
        if snap.head().is_none() {
            return Ok(Vec::new());
        }
        Ok(self.changed_paths(snap.parent_tree(), Some(snap.tree()))?)
    }
}

impl FsStore {
    /// The worktree's tree: with a cache recorded for the head's tree, the
    /// head's with only the changed paths rewritten, else every tree built.
    pub(crate) fn next_tree(
        &mut self,
        cached_head: Option<ObjectId>,
        cached: &BTreeMap<String, StatEntry>,
        files: &FileMap,
    ) -> Result<(ObjectId, Vec<(ObjectId, Object)>)> {
        let Some(head) = cached_head else {
            return Ok(files.tree_objects()?);
        };
        Ok(match cached.file_ops(files) {
            Some(ops) if ops.is_empty() => (head, Vec::new()),
            Some(ops) => (self.apply_changes(Some(head), &ops)?, Vec::new()),
            None => files.tree_objects()?,
        })
    }
}

impl Repo {
    /// Stores the trees and a snapshot of `tree` on `head` (and the merged
    /// side when `pending`), moves the head to it and ends the merge.
    pub(crate) fn write_snapshot(
        &self,
        store: &mut FsStore,
        head: Option<ObjectId>,
        tree: ObjectId,
        pending: Option<&PendingMerge>,
        vouched: Option<&FileMap>,
        tree_objects: &[(ObjectId, Object)],
    ) -> Result<ObjectId> {
        let parents: Vec<ObjectId> = head
            .into_iter()
            .chain(pending.map(PendingMerge::other))
            .collect();
        let commit = Commit::build()
            .tree(tree)
            .message(self.snapshot_message(&parents, pending))
            .parents(parents)
            .author(self.author())
            .time(crate::repo::UnixSecs::now().value())
            .git(None)
            .done();
        store.store_trees(vouched, tree_objects)?;
        let id = store.put(&Object::Commit(commit))?;
        self.set_head(id)?;
        if pending.is_some() {
            self.clear_pending_merge()?;
        }
        Ok(id)
    }
}
