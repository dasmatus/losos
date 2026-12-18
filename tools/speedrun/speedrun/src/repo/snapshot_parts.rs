//! What a snapshot is made from: the scan, the head, the changed files.

use super::{
    CacheState, FlattenTree, FsStore, Mode, Repo, Scan, StatCache, StatCacheFile, StatEntry,
    Tracked, WalkCtx, Walked, WorkTree,
};
use crate::error::Result;
use crate::watch::{Token, WatchAnswer};
use speedrun_core::glob::IgnoreSet;
use speedrun_core::hash::ObjectId;
use speedrun_core::tree::FileMap;
use std::collections::BTreeSet;
use std::path::PathBuf;

pub(crate) struct Snapshot {
    pub head: Option<ObjectId>,
    pub created: bool,
    pub tree: ObjectId,
    pub files: FileMap,
    /// First-parent tree of this snapshot's head (None for a root
    /// snapshot or no head). Changes vs the parent are computed
    /// lazily by `snapshot_changes`: most commands never need them,
    /// and computing them unconditionally made every command walk
    /// the diff.
    pub parent_tree: Option<ObjectId>,
    /// Per-file stat at snapshot time, for callers that verify
    /// inputs afterwards without re-reading unchanged files.
    pub stats: std::collections::BTreeMap<String, StatEntry>,
}

pub(crate) type FileOp = (String, Option<(Mode, ObjectId)>);

pub(crate) trait FileOps {
    /// The file-level changes from the cached file set to `files`, both
    /// sorted by path. None when one changed path lies under another (a
    /// file turned into a directory or back), which `apply_changes` does
    /// not take; the caller then rebuilds the tree whole.
    fn file_ops(&self, files: &FileMap) -> Option<Vec<FileOp>>;
}

impl FileOps for std::collections::BTreeMap<String, StatEntry> {
    fn file_ops(&self, files: &FileMap) -> Option<Vec<FileOp>> {
        let mut ops: Vec<FileOp> = Vec::new();
        let mut old = self.iter().peekable();
        let mut new = files.iter().peekable();
        loop {
            match (old.peek(), new.peek()) {
                (None, None) => break,
                (Some((op, _)), Some((np, _))) if op == np => {
                    let (_, o) = old.next()?;
                    let (p, n) = new.next()?;
                    if (o.mode, o.blob) != *n {
                        ops.push((p.clone(), Some(*n)));
                    }
                }
                (Some((op, _)), Some((np, _))) if op < np => {
                    let (p, _) = old.next()?;
                    ops.push((p.clone(), None));
                }
                (Some(_), None) => {
                    let (p, _) = old.next()?;
                    ops.push((p.clone(), None));
                }
                _ => {
                    let (p, n) = new.next()?;
                    ops.push((p.clone(), Some(*n)));
                }
            }
        }
        let paths: BTreeSet<&str> = ops.iter().map(|(p, _)| p.as_str()).collect();
        for p in &paths {
            let under = format!("{p}/");
            // Paths under `p/` sort together right from `p/` on.
            if paths
                .range::<&str, _>(under.as_str()..)
                .next()
                .is_some_and(|q| q.starts_with(&under))
            {
                return None;
            }
        }
        Some(ops)
    }
}

/// What a snapshot starts from: the worktree scanned against the stat
/// cache, and what the scan learned about the head.
pub(crate) struct Prepared {
    pub(crate) cache_path: PathBuf,
    pub(crate) cache: StatCache,
    /// The cache was written for the head's tree, so it lists exactly
    /// the head's files and stands in for reading that tree.
    pub(crate) cache_is_head: bool,
    pub(crate) has_gitmodules: bool,
    pub(crate) head_files: Option<FileMap>,
    pub(crate) scan: Scan,
    /// The watcher's token, kept once the stat cache is saved.
    pub(crate) watch_token: Option<Token>,
}

impl Repo {
    pub(crate) fn prepare_scan(
        &self,
        store: &mut FsStore,
        jobs: usize,
        head_tree: Option<ObjectId>,
        cache_state: CacheState,
    ) -> Result<Prepared> {
        let cache_path = self.meta_dir(&self.workspace).join("stat-cache");
        let patterns = IgnoreSet::new(&self.root.load_ignore_patterns());
        let has_patterns = !patterns.is_empty();
        let has_gitmodules = self.root.join(".gitmodules").exists();
        let ctx = WalkCtx {
            root: &self.root,
            patterns: &patterns,
            track_gitlinks: has_gitmodules,
        };
        // A walker mostly waits on the kernel: twice the workers when
        // warm. A cold disk wants many reads in flight whatever the
        // core count: sixteen measured fastest on two CPUs too.
        let walkers = match (jobs, cache_state) {
            (0 | 1, _) => 1,
            (_, CacheState::Warm) => (jobs * 2).min(16),
            (_, CacheState::Cold) => 16,
        };
        let (watch_token, changed) = match self.ask_watcher() {
            Some(WatchAnswer::Changes(t, paths)) if !has_gitmodules => (Some(t), Some(paths)),
            Some(WatchAnswer::Changes(t, _) | WatchAnswer::Full(t)) => (Some(t), None),
            None => (None, None),
        };
        let (walked, cache) = match changed {
            Some(paths) => {
                let cache = cache_path.load_stat_cache();
                match cache.walk_changed(&ctx, &paths, walkers)? {
                    Some(walked) => {
                        tracing::debug!(paths = paths.len(), "walked the watcher's changes");
                        (walked, cache)
                    }
                    None => (self.root.walk_tree("", &ctx, walkers)?, cache),
                }
            }
            None => self.walk_beside_cache(&ctx, &cache_path, walkers)?,
        };
        // A cache written for the head's tree lists exactly the head's
        // files, so it stands in for reading the head tree.
        let cache_is_head = cache.tree.is_some() && cache.tree == head_tree;
        // The head tree's file set, when ignore patterns or submodules are
        // in play: tracked files are exempt from ignore patterns (a
        // force-added file must not vanish from the next snapshot), and
        // gitlink entries are reattached from it below. With no patterns
        // and no .gitmodules the scan needs neither, and status stays a
        // pure stat walk.
        let head_files: Option<FileMap> = match head_tree {
            Some(t)
                if has_gitmodules
                    || (has_patterns && !cache_is_head && !walked.held.is_empty()) =>
            {
                Some(store.flatten_root(&t)?)
            }
            _ => None,
        };
        let tracked = match (&head_files, has_patterns) {
            (Some(m), true) => Tracked::Head(m),
            (None, true) if cache_is_head => Tracked::Cache(&cache.entries),
            _ => Tracked::Nothing,
        };
        let scan = store.scan_worktree(jobs, &ctx, walked, tracked, &cache)?;
        Ok(Prepared {
            cache_path,
            cache,
            cache_is_head,
            has_gitmodules,
            head_files,
            scan,
            watch_token,
        })
    }
}

impl Repo {
    /// The full walk, with the stat cache read on a thread of its own
    /// meanwhile: neither needs the other until the walk is done.
    fn walk_beside_cache(
        &self,
        ctx: &WalkCtx,
        cache_path: &std::path::Path,
        walkers: usize,
    ) -> Result<(Walked, StatCache)> {
        let (walked, cache) = std::thread::scope(|s| {
            let loading = s.spawn(|| cache_path.load_stat_cache());
            let walked = self.root.walk_tree("", ctx, walkers);
            (walked, loading.join().unwrap_or_default())
        });
        Ok((walked?, cache))
    }
}
