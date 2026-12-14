//! What a snapshot is made from: the scan, the head, the changed files.

use super::*;
use crate::error::{Fail, Result};
use speedrun_core::glob::IgnoreSet;
use speedrun_core::hash::ObjectId;
use speedrun_core::object::{Commit, Object};
use speedrun_core::store::Store;
use speedrun_core::tree::{flatten_root, FileMap};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

pub struct Snapshot {
    pub head: Option<ObjectId>,
    pub created: bool,
    pub tree: ObjectId,
    pub files: FileMap,
    /// First-parent tree of this snapshot's head (None for a root
    /// snapshot or no head). Changes vs the parent are computed
    /// lazily by snapshot_changes: most commands never need them,
    /// and computing them unconditionally made every command walk
    /// the diff.
    pub parent_tree: Option<ObjectId>,
    /// Per-file stat at snapshot time, for callers that verify
    /// inputs afterwards without re-reading unchanged files.
    pub stats: std::collections::BTreeMap<String, StatEntry>,
}

pub fn tree_of_commit<S: Store>(store: &mut S, id: ObjectId) -> Result<ObjectId> {
    match store.get(&id)? {
        Some(Object::Commit(c)) => Ok(c.tree),
        Some(other) => Err(Fail::new(
            "speedrun::store",
            format!("expected a commit, got {}", other.kind()),
        )),
        None => Err(Fail::from(speedrun_core::Error::Missing(id))),
    }
}

pub fn commit_of(store: &mut FsStore, id: ObjectId) -> Result<Commit> {
    match store.get(&id)? {
        Some(Object::Commit(c)) => Ok(c),
        Some(other) => Err(Fail::new(
            "speedrun::store",
            format!("expected a commit, got {}", other.kind()),
        )),
        None => Err(Fail::from(speedrun_core::Error::Missing(id))),
    }
}

pub(crate) type FileOp = (String, Option<(u32, ObjectId)>);

/// The file-level changes from the cached file set to `files`, both
/// sorted by path. None when one changed path lies under another (a
/// file turned into a directory or back), which `apply_changes` does
/// not take; the caller then rebuilds the tree whole.
pub(crate) fn file_ops(
    cached: &BTreeMap<String, StatEntry>,
    files: &FileMap,
) -> Option<Vec<FileOp>> {
    let mut ops: Vec<FileOp> = Vec::new();
    let mut old = cached.iter().peekable();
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
}

pub(crate) fn prepare_scan(
    repo: &Repo,
    store: &mut FsStore,
    jobs: usize,
    head_tree: Option<ObjectId>,
) -> Result<Prepared> {
    let cache_path = repo.meta_dir(&repo.workspace).join("stat-cache");
    let patterns = IgnoreSet::new(&load_ignore_patterns(&repo.root));
    let has_patterns = !patterns.is_empty();
    let has_gitmodules = repo.root.join(".gitmodules").exists();
    let ctx = WalkCtx {
        patterns: &patterns,
        track_gitlinks: has_gitmodules,
    };
    // The stat cache is read on a thread of its own while the walk
    // runs: neither needs the other until the walk is done.
    let (walked, cache) = std::thread::scope(|s| {
        let loading = s.spawn(|| load_stat_cache(&cache_path));
        // Twice the workers: a walker mostly waits on the kernel (and
        // on the disk when cold), which measured faster both ways.
        let walkers = if jobs <= 1 { 1 } else { (jobs * 2).min(16) };
        let walked = walk_tree(&repo.root, "", &ctx, walkers);
        (walked, loading.join().unwrap_or_default())
    });
    let walked = walked?;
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
            if has_gitmodules || (has_patterns && !cache_is_head && !walked.held.is_empty()) =>
        {
            Some(flatten_root(store, &t)?)
        }
        _ => None,
    };
    let tracked = match (&head_files, has_patterns) {
        (_, false) => Tracked::Nothing,
        (Some(m), true) => Tracked::Head(m),
        (None, true) if cache_is_head => Tracked::Cache(&cache.entries),
        (None, true) => Tracked::Nothing,
    };
    let scan = scan_worktree(store, jobs, &ctx, walked, tracked, &cache)?;
    Ok(Prepared {
        cache_path,
        cache,
        cache_is_head,
        has_gitmodules,
        head_files,
        scan,
    })
}
