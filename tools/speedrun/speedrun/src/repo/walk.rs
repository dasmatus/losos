//! The worktree walk: which files exist, with their stats.

use super::*;
use crate::error::{Fail, Result};
use speedrun_core::glob::IgnoreSet;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone)]
pub(crate) struct WalkEntry {
    pub(crate) rel: String,
    pub(crate) abs: PathBuf,
    /// size, mtime, mode and is-link from the walk's own lstat, taken
    /// relative to the open directory: a stat by the full path
    /// resolved every component again, and that lookup was most of
    /// the kernel time of a no-op status.
    pub(crate) stat: Option<(u64, i128, u32, bool)>,
}

pub(crate) const SKIP_DIRS_ANYWHERE: [&str; 4] = [".git", "node_modules", "__pycache__", ".direnv"];

pub(crate) fn load_ignore_patterns(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    for name in [".speedrunignore", ".gitignore"] {
        if let Ok(text) = fs::read_to_string(root.join(name)) {
            out.extend(
                text.lines()
                    .map(|l| l.trim().to_string())
                    .filter(|l| !l.is_empty() && !l.starts_with('#')),
            );
        }
    }
    out
}

/// A path the ignore patterns or the always-skipped names dropped. It
/// is set aside rather than lost, because a path the head tracks stays
/// in (git semantics), and which paths the head tracks is known only
/// after the stat cache is read, which happens beside the walk.
pub(crate) struct Held {
    pub(crate) rel: String,
    pub(crate) abs: PathBuf,
    pub(crate) dir: bool,
    pub(crate) stat: Option<(u64, i128, u32, bool)>,
}

/// What a walk found: files, gitlink dirs, and the held-back paths.
#[derive(Default)]
pub(crate) struct Walked {
    pub(crate) files: Vec<WalkEntry>,
    pub(crate) gitlinks: Vec<String>,
    pub(crate) held: Vec<Held>,
}

pub(crate) struct WalkCtx<'a> {
    pub(crate) patterns: &'a IgnoreSet,
    pub(crate) track_gitlinks: bool,
}

/// Walk the tree under `start` (`prefix` is its path in the tree)
/// with `workers` threads sharing one stack of directories, so a big
/// subtree is split among them instead of landing on one thread.
/// Results are in no particular order.
pub(crate) fn walk_tree(
    start: &Path,
    prefix: &str,
    ctx: &WalkCtx,
    workers: usize,
) -> Result<Walked> {
    let mut out = Walked::default();
    let first = collect_level(start, prefix, ctx, &mut out)?;
    if workers <= 1 || first.is_empty() {
        let mut stack = first;
        while let Some((rel, abs)) = stack.pop() {
            stack.extend(collect_level(&abs, &rel, ctx, &mut out)?);
        }
        return Ok(out);
    }
    use std::sync::{Condvar, Mutex};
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
                        let found = collect_level(&abs, &rel, ctx, &mut mine);
                        let Ok(mut q) = queue.lock() else { break };
                        q.1 -= 1;
                        let failed = failure.lock().map(|f| f.is_some()).unwrap_or(true);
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
