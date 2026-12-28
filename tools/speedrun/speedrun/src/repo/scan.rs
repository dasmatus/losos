//! Scanning the worktree against the stat cache.

use super::{
    FsStore, KeysUnder, Pending, Processed, RacyWindow, StatCache, StatEntry, WalkCtx, WalkEntry,
    Walked, WorkTree,
};
use crate::error::{Fail, Result};
use speedrun_core::tree::FileMap;
use std::collections::BTreeMap;
use std::path::Path;

/// The files the head tracks, for bringing back ignored paths: the
/// head's flattened tree, or a stat cache recorded for that same tree.
#[derive(Clone, Copy)]
pub(crate) enum Tracked<'a> {
    Nothing,
    Head(&'a FileMap),
    Cache(&'a BTreeMap<String, StatEntry>),
}

impl Tracked<'_> {
    fn file(self, rel: &str) -> bool {
        match self {
            Tracked::Nothing => false,
            Tracked::Head(m) => m.contains_key(rel),
            Tracked::Cache(m) => m.contains_key(rel),
        }
    }

    /// Does the head track anything under directory `rel`?
    fn dir(self, rel: &str) -> bool {
        let prefix = format!("{rel}/");
        match self {
            Tracked::Nothing => false,
            Tracked::Head(m) => m.has_key_under(&prefix),
            Tracked::Cache(m) => m.has_key_under(&prefix),
        }
    }
}

/// What one lstat of a walked file says against the stat cache.
pub(crate) enum Probe {
    Hit(String, StatEntry),
    Miss(Pending),
}

impl WalkEntry {
    pub(crate) fn probe(self, cached: Option<&StatEntry>, written_ns: i128, root: &Path) -> Probe {
        // The walk's lstat gives both the link check and the stat parts;
        // a file it could not stat is read and hashed.
        let Some((size, mtime_ns, mode, is_link)) = self.stat() else {
            return Probe::Miss(
                Pending::build()
                    .abs(root.join(self.rel()))
                    .entry(self)
                    .pre(None)
                    .done(),
            );
        };
        // A stat-cache hit is trusted without a store probe: the snapshot
        // path verifies blob presence before committing (see
        // ensure_snapshot), and probing every file on every status was a
        // stat per file on top of the walk's own.
        match cached.filter(|c| {
            c.size() == size
                && c.mtime_ns() == mtime_ns
                && c.mode() == mode
                && c.mtime_ns().saturating_add(RacyWindow::Nanos.nanos()) < written_ns
        }) {
            Some(c) => Probe::Hit(self.into_rel(), c.clone()),
            None => Probe::Miss(
                Pending::build()
                    .abs(root.join(self.rel()))
                    .entry(self)
                    .pre(Some((size, mtime_ns, mode, is_link)))
                    .done(),
            ),
        }
    }
}

/// A worktree scan: the files, their stats, the gitlink dirs met, and
/// whether every file hit the cache and the file set is the cache's.
#[derive(losos_fields::Fields)]
#[fields(parts)]
pub(crate) struct Scan {
    files: FileMap,
    stats: BTreeMap<String, StatEntry>,
    gitlink_dirs: Vec<String>,
    unchanged: bool,
}

impl FsStore {
    pub(crate) fn scan_worktree(
        &mut self,
        jobs: usize,
        ctx: &WalkCtx,
        walked: Walked,
        tracked: Tracked,
        cache: &StatCache,
    ) -> Result<Scan> {
        // Held-back paths the head tracks come back in (and a tracked
        // directory is walked, its own ignored paths held again).
        let (mut walk, mut gitlink_dirs, mut held) = walked.into_parts();
        while let Some(h) = held.pop() {
            if h.dir() {
                if tracked.dir(h.rel()) {
                    let more = h.abs().walk_tree(h.rel(), ctx, 1)?.into_parts();
                    walk.extend(more.0);
                    gitlink_dirs.extend(more.1);
                    held.extend(more.2);
                }
            } else if tracked.file(h.rel()) {
                let stat = h.stat();
                walk.push(WalkEntry::new(h.into_rel(), stat));
            }
        }
        walk.sort_unstable_by(|a, b| a.rel().cmp(b.rel()));

        let mut pending: Vec<Pending> = Vec::new();
        let mut hits: Vec<(String, StatEntry)> = Vec::with_capacity(walk.len());
        // Both sides are sorted by path: one pass pairs them up, with no
        // lookup per file.
        let mut cached = cache.entries().iter().peekable();
        for e in walk {
            while cached
                .next_if(|(k, _)| k.as_str() < e.rel().as_str())
                .is_some()
            {}
            let entry = cached.next_if(|(k, _)| **k == *e.rel()).map(|(_, c)| c);
            match e.probe(entry, cache.written_ns(), ctx.root()) {
                Probe::Hit(rel, c) => hits.push((rel, c)),
                Probe::Miss(m) => pending.push(m),
            }
        }
        // Sorted input: the maps are bulk-built, not inserted one by one.
        let mut files: FileMap = hits
            .iter()
            .map(|(rel, c)| (rel.clone(), (c.mode(), c.blob())))
            .collect();
        let mut stats: BTreeMap<String, StatEntry> = hits.into_iter().collect();
        let pending_was_empty = pending.is_empty();
        if !pending_was_empty {
            tracing::debug!(files = pending.len(), "read again");
        }
        // Hash pending files in parallel waves (bounded memory: a wave's
        // chunk bytes are dropped once written), one writer thread here.
        // Worker count is the caller's; the hashing is CPU work and
        // shares nothing between files.
        let workers = jobs.max(1);
        for wave in pending.chunks(128) {
            let results: std::result::Result<Vec<Processed>, String> = std::thread::scope(|s| {
                let mut handles = Vec::new();
                let chunk_size = wave.len().div_ceil(workers).max(1);
                for slice in wave.chunks(chunk_size) {
                    handles.push(
                        s.spawn(move || slice.iter().map(Pending::process).collect::<Vec<_>>()),
                    );
                }
                let mut all = Vec::new();
                for h in handles {
                    match h.join() {
                        Ok(v) => {
                            for item in v {
                                match item {
                                    Ok(p) => all.push(p),
                                    Err(e) => return Err(e),
                                }
                            }
                        }
                        Err(_) => return Err("worker thread panicked".to_string()),
                    }
                }
                Ok(all)
            });
            let groups = results.map_err(|e| Fail::new("speedrun::scan", e))?;
            for p in groups {
                let (rel, mode, blob, stat, objects) = p.into_parts();
                for (oid, obj) in &objects {
                    self.put_known(*oid, obj)?;
                }
                files.insert(rel.clone(), (mode, blob));
                stats.insert(rel, stat);
            }
        }

        let unchanged = pending_was_empty && stats.len() == cache.entries().len();
        Ok(Scan {
            files,
            stats,
            gitlink_dirs,
            unchanged,
        })
    }
}
