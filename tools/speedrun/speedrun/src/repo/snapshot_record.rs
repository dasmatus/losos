//! Recording a snapshot: gitlinks kept, trees stored, the message.

use super::*;
use crate::error::{Fail, Result};
use speedrun_core::hash::ObjectId;
use speedrun_core::object::Object;
use speedrun_core::store::Store;
use speedrun_core::tree::{changed_paths, flatten_root, FileMap, PathChange};

/// Preserve gitlink entries from the head tree: a submodule checks out
/// as an empty dir or a nested repo, neither of which the scan
/// represents as files. Without this the next snapshot would silently
/// delete the submodule (and export would lose it). Only called when
/// .gitmodules declares submodules.
pub(crate) fn reattach_gitlinks(
    repo: &Repo,
    store: &mut FsStore,
    head: ObjectId,
    head_files: Option<&FileMap>,
    files: &mut FileMap,
    gitlink_dirs: &[String],
) -> Result<()> {
    let flattened;
    let head_files = match head_files {
        Some(m) => m,
        None => {
            let tree = commit_of(store, head)?.tree;
            flattened = flatten_root(store, &tree)?;
            &flattened
        }
    };
    for (path, entry) in head_files {
        if entry.0 != speedrun_core::object::MODE_GITLINK {
            continue;
        }
        let dest = repo.root.join(path);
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

/// Before a snapshot is recorded: the blobs the stat cache vouched for
/// must actually be in the store (a gc could have taken one), and the
/// tree objects computed purely go in. A cache recorded for the head's
/// tree vouches only for blobs the head reaches, which gc keeps, and the
/// files that missed it were just stored: then `vouched` is None.
pub(crate) fn store_trees(
    store: &mut FsStore,
    vouched: Option<&FileMap>,
    tree_objects: &[(ObjectId, Object)],
) -> Result<()> {
    for (_, blob) in vouched.into_iter().flat_map(|m| m.values()) {
        if !store.has(blob)? {
            return Err(Fail::new(
                "speedrun::missing-blob",
                format!("blob {} referenced by the stat cache is not in the store", blob.to_hex()),
            )
            .help("delete .speedrun/workspaces/*/stat-cache and run status again to re-hash, or restore the object with `speedrun sync pull`"));
        }
    }
    for (id, obj) in tree_objects {
        store.put_known(*id, obj)?;
    }
    Ok(())
}

pub(crate) fn snapshot_message(
    repo: &Repo,
    parents: &[ObjectId],
    pending: Option<&PendingMerge>,
) -> String {
    if let Some(p) = pending {
        format!("speedrun: merge {}", p.label)
    } else if parents.is_empty() {
        format!(
            "speedrun: initial snapshot of workspace '{}'",
            repo.workspace
        )
    } else {
        format!(
            "speedrun: auto-snapshot of workspace '{}' at {}",
            repo.workspace,
            format_time(now_secs())
        )
    }
}

/// The changes of this snapshot vs its first parent, computed on
/// demand (status/diff/check only).
pub fn snapshot_changes(store: &mut FsStore, snap: &Snapshot) -> Result<Vec<PathChange>> {
    if snap.head.is_none() {
        return Ok(Vec::new());
    }
    Ok(changed_paths(store, snap.parent_tree, Some(snap.tree))?)
}
