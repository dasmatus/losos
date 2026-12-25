//! The worktree walk: which files exist, with their stats.

use super::{Mode, NameSet, WalkLevel};
use crate::error::{Fail, Result};
use speedrun_core::glob::IgnoreSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex};

#[derive(Clone, losos_fields::Fields)]
#[fields(get(rel), copy(stat), take(rel), new)]
pub(crate) struct WalkEntry {
    rel: String,
    /// size, mtime, mode and is-link from the walk's own lstat, taken
    /// relative to the open directory: a stat by the full path
    /// resolved every component again, and that lookup was most of
    /// the kernel time of a no-op status.
    stat: Option<(u64, i128, Mode, bool)>,
}

/// Folders the walk never enters, at any depth.
#[derive(Clone, Copy)]
pub(crate) enum SkippedDir {
    Git,
    NodeModules,
    PyCache,
    Direnv,
}

impl NameSet for SkippedDir {
    fn all() -> &'static [Self] {
        &[Self::Git, Self::NodeModules, Self::PyCache, Self::Direnv]
    }

    fn name(self) -> &'static str {
        match self {
            Self::Git => ".git",
            Self::NodeModules => "node_modules",
            Self::PyCache => "__pycache__",
            Self::Direnv => ".direnv",
        }
    }
}

pub(crate) trait WorkTree {
    fn load_ignore_patterns(&self) -> Vec<String>;

    /// Walk the tree under `start` (`prefix` is its path in the tree)
    /// with `workers` threads sharing one stack of directories, so a big
    /// subtree is split among them instead of landing on one thread.
    /// Results are in no particular order.
    fn walk_tree(&self, prefix: &str, ctx: &WalkCtx, workers: usize) -> Result<Walked>;
}

impl WorkTree for std::path::Path {
    fn load_ignore_patterns(&self) -> Vec<String> {
        let mut out = Vec::new();
        for name in [".speedrunignore", ".gitignore"] {
            if let Ok(text) = fs::read_to_string(self.join(name)) {
                out.extend(
                    text.lines()
                        .map(|l| l.trim().to_string())
                        .filter(|l| !l.is_empty() && !l.starts_with('#')),
                );
            }
        }
        out
    }

    fn walk_tree(&self, prefix: &str, ctx: &WalkCtx, workers: usize) -> Result<Walked> {
        let mut out = Walked::default();
        let first = self.collect_level(prefix, ctx, &mut out)?;
        if workers <= 1 || first.is_empty() {
            let mut stack = first;
            while let Some((rel, abs)) = stack.pop() {
                stack.extend(abs.collect_level(&rel, ctx, &mut out)?);
            }
            return Ok(out);
        }
        // The stack of directories left and how many workers hold one.
        let queue: Mutex<(Vec<(String, PathBuf)>, usize)> = Mutex::new((first, 0));
        let ready = Condvar::new();
        let failure: Mutex<Option<String>> = Mutex::new(None);
        let parts: Vec<Walked> = std::thread::scope(|s| {
            let handles: Vec<_> = (0..workers)
                .map(|_| {
                    s.spawn(|| {
                        let mut mine = Walked::default();
                        loop {
                            let next = {
                                let Ok(mut q) = queue.lock() else { break };
                                loop {
                                    if let Some(d) = q.0.pop() {
                                        q.1 += 1;
                                        break Some(d);
                                    }
                                    if q.1 == 0 {
                                        break None;
                                    }
                                    q = match ready.wait(q) {
                                        Ok(q) => q,
                                        Err(_) => return mine,
                                    };
                                }
                            };
                            let Some((rel, abs)) = next else {
                                ready.notify_all();
                                break;
                            };
                            let found = abs.collect_level(&rel, ctx, &mut mine);
                            let Ok(mut q) = queue.lock() else { break };
                            q.1 -= 1;
                            let failed = failure.lock().map_or(true, |f| f.is_some());
                            match found {
                                Ok(subdirs) if !failed => q.0.extend(subdirs),
                                Ok(_) => {}
                                Err(e) => {
                                    if let Ok(mut f) = failure.lock() {
                                        f.get_or_insert_with(|| e.to_string());
                                    }
                                    // Drain so every worker stops.
                                    q.0.clear();
                                }
                            }
                            drop(q);
                            ready.notify_all();
                        }
                        mine
                    })
                })
                .collect();
            handles.into_iter().filter_map(|h| h.join().ok()).collect()
        });
        if let Some(msg) = failure.into_inner().ok().flatten() {
            return Err(Fail::new("speedrun::scan", msg));
        }
        for part in parts {
            out.files.extend(part.files);
            out.gitlinks.extend(part.gitlinks);
            out.held.extend(part.held);
        }
        Ok(out)
    }
}

/// A path the ignore patterns or the always-skipped names dropped. It
/// is set aside rather than lost, because a path the head tracks stays
/// in (git semantics), and which paths the head tracks is known only
/// after the stat cache is read, which happens beside the walk.
#[derive(losos_fields::Fields)]
#[fields(get(rel, abs, dir), copy(stat), take(rel), build)]
pub(crate) struct Held {
    rel: String,
    abs: PathBuf,
    dir: bool,
    stat: Option<(u64, i128, Mode, bool)>,
}

/// What a walk found: files, gitlink dirs, and the held-back paths.
#[derive(Default, losos_fields::Fields)]
#[fields(get, edit, parts)]
pub(crate) struct Walked {
    files: Vec<WalkEntry>,
    gitlinks: Vec<String>,
    held: Vec<Held>,
}

#[derive(losos_fields::Fields)]
#[fields(get, build)]
pub(crate) struct WalkCtx<'a> {
    root: &'a Path,
    patterns: &'a IgnoreSet,
    track_gitlinks: bool,
}
