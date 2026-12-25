//! The auto-commit: snapshot the workspace when its tree moved.

use super::{FsStore, Objects, Repo, Snapshot, StatCacheFile, StatEntry};
use crate::error::Result;
use crate::watch::Token;
use speedrun_core::hash::ObjectId;
use speedrun_core::tree::FileMap;
use speedrun_core::Commit;
use std::collections::BTreeMap;
use tracing::{info, warn};

impl Repo {
    /// Snapshot the current workspace if its tree moved. This is the
    /// auto-commit: called at the top of every command that looks at the
    /// worktree (all but log), so an edit is committed by the next such
    /// speedrun run in that workspace — never by a daemon, never mid-edit.
    pub(crate) fn ensure_snapshot(&self, store: &mut FsStore, jobs: usize) -> Result<Snapshot> {
        let (snap, token) = self.snapshot_with_token(store, jobs)?;
        if let Some(t) = token {
            self.remember_watch_token(t);
        }
        Ok(snap)
    }

    /// The snapshot, and the watcher's token once the stat cache is saved.
    fn snapshot_with_token(
        &self,
        store: &mut FsStore,
        jobs: usize,
    ) -> Result<(Snapshot, Option<Token>)> {
        let (head, cache_state) = self.head_with_cache_state()?;
        let head_commit = match head {
            Some(h) => Some(store.commit_of(&h)?),
            None => None,
        };
        let head_tree = head_commit.as_ref().map(Commit::tree);
        let (cache_path, cache, cache_is_head, has_gitmodules, head_files, scan, watch_token) =
            self.prepare_scan(store, jobs, head_tree, cache_state)?
                .into_parts();
        let (mut files, stats, gitlink_dirs, unchanged) = scan.into_parts();
        if let (Some(h), true) = (head, has_gitmodules) {
            self.reattach_gitlinks(store, h, head_files.as_ref(), &mut files, &gitlink_dirs)?;
        }
        let parent_tree = match head_commit.as_ref().and_then(|c| c.parents().first()) {
            Some(p) => Some(store.commit_of(p)?.tree()),
            None => None,
        };
        // Every file hit the cache and the set is the cache's: the tree is
        // the one recorded with it, and nothing needs rebuilding or hashing.
        let cached = cache.tree().filter(|_| unchanged && !has_gitmodules);
        if let (Some(t), Some(h)) = (cached, head_tree) {
            if t == h && self.pending_merge(self.workspace())?.is_none() {
                return Ok((
                    Snapshot::kept(head, t, files, parent_tree, stats),
                    watch_token,
                ));
            }
        }
        let cached_head = head_tree.filter(|_| cache_is_head && !has_gitmodules);
        let (tree, tree_objects) = store.next_tree(cached_head, cache.entries(), &files)?;
        // The tree is recorded with the stats only once it is in the store:
        // the head's, or the snapshot made below.
        // A file read again (too new for its stat to vouch for it) saves the
        // cache even with the same stats: the new write time clears it, or
        // it would be read on every run until another edit.
        let save_cache = |stats: &BTreeMap<String, StatEntry>, stored: Option<ObjectId>| {
            let stored = stored.filter(|_| !has_gitmodules);
            if !unchanged || *stats != *cache.entries() || stored != cache.tree() {
                cache_path.save_stat_cache(stats, stored)
            } else {
                Ok(())
            }
        };

        if head.is_none() && files.is_empty() {
            // A fresh repository's empty worktree is not a snapshot;
            // committing it would orphan an empty root commit that no
            // command asked for.
            save_cache(&stats, None)?;
            return Ok((Snapshot::kept(None, tree, files, None, stats), watch_token));
        }

        // A stopped merge: wait while any marker is left, then record it
        // with both parents, even when the resolution equals our tree.
        let pending = match head {
            Some(_) => self.pending_merge(self.workspace())?,
            None => None,
        };
        if let Some(p) = &pending {
            let unresolved = self.unresolved_paths(p);
            if !unresolved.is_empty() {
                warn!(
                    files = %unresolved.join(", "),
                    "merge from {} waits: conflict markers left", p.label()
                );
                save_cache(&stats, None)?;
                return Ok((
                    Snapshot::kept(head, head_tree.unwrap_or(tree), files, parent_tree, stats),
                    watch_token,
                ));
            }
        }

        if head_tree == Some(tree) && pending.is_none() {
            save_cache(&stats, Some(tree))?;
            return Ok((
                Snapshot::kept(head, tree, files, parent_tree, stats),
                watch_token,
            ));
        }

        let vouched = if cache_is_head { None } else { Some(&files) };
        let id =
            self.write_snapshot(store, head, tree, pending.as_ref(), vouched, &tree_objects)?;
        save_cache(&stats, Some(tree))?;
        info!(workspace = %self.workspace(), snapshot = %id.short(), "auto-snapshot");
        let snap = Snapshot::build()
            .head(Some(id))
            .created(true)
            .tree(tree)
            .files(files)
            .parent_tree(head_tree)
            .stats(stats)
            .done();
        Ok((snap, watch_token))
    }
}

impl Snapshot {
    /// The outcome when nothing new was recorded.
    fn kept(
        head: Option<ObjectId>,
        tree: ObjectId,
        files: FileMap,
        parent_tree: Option<ObjectId>,
        stats: BTreeMap<String, StatEntry>,
    ) -> Self {
        Snapshot::build()
            .head(head)
            .created(false)
            .tree(tree)
            .files(files)
            .parent_tree(parent_tree)
            .stats(stats)
            .done()
    }
}
