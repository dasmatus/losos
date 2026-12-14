//! The auto-commit: snapshot the workspace when its tree moved.

use super::*;
use crate::error::Result;
use speedrun_core::hash::ObjectId;
use speedrun_core::object::{Commit, Object};
use speedrun_core::store::Store;
use speedrun_core::tree::tree_objects;
use std::collections::BTreeMap;
use tracing::{info, warn};

/// Snapshot the current workspace if its tree moved. This is the
/// auto-commit: called at the top of every command that looks at the
/// worktree (all but log), so an edit is committed by the next such
/// speedrun run in that workspace — never by a daemon, never mid-edit.
pub fn ensure_snapshot(repo: &Repo, store: &mut FsStore, jobs: usize) -> Result<Snapshot> {
    let head = repo.head_id()?;
    let head_commit = match head {
        Some(h) => Some(commit_of(store, h)?),
        None => None,
    };
    let head_tree = head_commit.as_ref().map(|c| c.tree);
    let Prepared {
        cache_path,
        cache,
        cache_is_head,
        has_gitmodules,
        head_files,
        scan,
    } = prepare_scan(repo, store, jobs, head_tree)?;
    let Scan {
        mut files,
        stats,
        gitlink_dirs,
        unchanged,
    } = scan;
    if let (Some(h), true) = (head, has_gitmodules) {
        reattach_gitlinks(
            repo,
            store,
            h,
            head_files.as_ref(),
            &mut files,
            &gitlink_dirs,
        )?;
    }
    let parent_tree = match head_commit.as_ref().and_then(|c| c.parents.first()) {
        Some(p) => Some(tree_of_commit(store, *p)?),
        None => None,
    };
    // Every file hit the cache and the set is the cache's: the tree is
    // the one recorded with it, and nothing needs rebuilding or hashing.
    let cached = cache.tree.filter(|_| unchanged && !has_gitmodules);
    if let (Some(t), Some(h)) = (cached, head_tree) {
        if t == h && pending_merge(repo, &repo.workspace)?.is_none() {
            return Ok(Snapshot {
                head,
                created: false,
                tree: t,
                files,
                parent_tree,
                stats,
            });
        }
    }
    // With a cache recorded for the head's tree, the new tree is the
    // head's with only the changed paths rewritten: the trees on those
    // paths are read and written, instead of every tree of the
    // worktree being rebuilt, hashed and probed in the store.
    let delta = match head_tree {
        Some(h) if cache_is_head && !has_gitmodules => {
            file_ops(&cache.entries, &files).map(|ops| (h, ops))
        }
        _ => None,
    };
    let (tree, tree_objects) = match delta {
        Some((h, ops)) if ops.is_empty() => (h, Vec::new()),
        Some((h, ops)) => (
            speedrun_core::tree::apply_changes(store, Some(h), &ops)?,
            Vec::new(),
        ),
        None => tree_objects(&files)?,
    };
    // The tree is recorded with the stats only once it is in the store:
    // the head's, or the snapshot made below.
    let save_cache = |stats: &BTreeMap<String, StatEntry>, stored: Option<ObjectId>| {
        let stored = stored.filter(|_| !has_gitmodules);
        if *stats != cache.entries || stored != cache.tree {
            save_stat_cache(&cache_path, stats, stored)
        } else {
            Ok(())
        }
    };

    if head.is_none() && files.is_empty() {
        // A fresh repository's empty worktree is not a snapshot;
        // committing it would orphan an empty root commit that no
        // command asked for.
        save_cache(&stats, None)?;
        return Ok(Snapshot {
            head: None,
            created: false,
            tree,
            files,
            parent_tree: None,
            stats,
        });
    }

    // A stopped merge: wait while any marker is left, then record it
    // with both parents, even when the resolution equals our tree.
    let pending = match head {
        Some(_) => pending_merge(repo, &repo.workspace)?,
        None => None,
    };
    if let Some(p) = &pending {
        let unresolved = unresolved_paths(repo, p);
        if !unresolved.is_empty() {
            warn!(
                files = %unresolved.join(", "),
                "merge from {} waits: conflict markers left", p.label
            );
            save_cache(&stats, None)?;
            return Ok(Snapshot {
                head,
                created: false,
                tree: head_tree.unwrap_or(tree),
                files,
                parent_tree,
                stats,
            });
        }
    }

    if head_tree == Some(tree) && pending.is_none() {
        save_cache(&stats, Some(tree))?;
        return Ok(Snapshot {
            head,
            created: false,
            tree,
            files,
            parent_tree,
            stats,
        });
    }

    let vouched = if cache_is_head { None } else { Some(&files) };
    let parents: Vec<ObjectId> = head
        .into_iter()
        .chain(pending.as_ref().map(|p| p.other))
        .collect();
    let commit = Commit {
        tree,
        message: snapshot_message(repo, &parents, pending.as_ref()),
        parents,
        author: repo.author(),
        time: now_secs(),
    };
    store_trees(store, vouched, &tree_objects)?;
    let id = store.put(&Object::Commit(commit))?;
    repo.set_head(id)?;
    save_cache(&stats, Some(tree))?;
    if pending.is_some() {
        clear_pending_merge(repo)?;
    }
    info!(workspace = %repo.workspace, snapshot = %id.short(), "auto-snapshot");
    Ok(Snapshot {
        head: Some(id),
        created: true,
        tree,
        files,
        parent_tree: head_tree,
        stats,
    })
}
