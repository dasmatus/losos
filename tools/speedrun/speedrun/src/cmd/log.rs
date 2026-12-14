//! log, with a read-ahead of the commits its last walk listed.

use crate::error::Result;
use crate::open;
use crate::repo::{commit_of, format_time, FsStore};
use std::collections::BTreeSet;
use std::path::PathBuf;

/// History as recorded: like `git log`, log reads snapshots and never
/// scans the worktree, so it costs the commits it prints. Pending edits
/// are recorded by the next command that writes (status, snapshot,
/// diff, sync).
pub(crate) fn cmd_log(limit: usize) -> Result<()> {
    let (repo, mut store) = open()?;
    let Some(head) = repo.head_id()? else {
        out!("no snapshots yet in workspace '{}'", repo.workspace);
        return Ok(());
    };
    let hint_path = repo.meta_dir(&repo.workspace).join("log-hint");
    let hint = read_log_hint(&hint_path);
    let warm = if limit > 0 {
        limit.min(hint.len())
    } else {
        hint.len()
    };
    warm_objects(&store, &hint[..warm]);
    let mut walked = Vec::new();
    let mut seen: BTreeSet<speedrun_core::ObjectId> = BTreeSet::new();
    let mut stack = vec![head];
    let mut shown = 0usize;
    while let Some(id) = stack.pop() {
        if !seen.insert(id) {
            continue;
        }
        if limit > 0 && shown >= limit {
            break;
        }
        let c = commit_of(&mut store, id)?;
        if walked.len() < LOG_HINT_MAX {
            walked.push(id);
        }
        shown += 1;
        let first = c.message.lines().next().unwrap_or("");
        out!("{} {} {}", id.short(), format_time(c.time), c.author);
        if c.parents.len() > 1 {
            let ps: Vec<String> = c.parents.iter().map(|p| p.short()).collect();
            out!("  parents: {}", ps.join(", "));
        }
        out!("  {first}");
        for p in c.parents.iter().rev() {
            stack.push(*p);
        }
    }
    if !hint.starts_with(&walked) {
        write_log_hint(&hint_path, &walked);
    }
    Ok(())
}

/// Most commits `log-hint` lists.
pub(crate) const LOG_HINT_MAX: usize = 256;

/// The commits the last `log` walked, newest first: only a list of
/// files to read ahead, so a stale or broken one costs a few reads and
/// never changes what `log` prints.
pub(crate) fn read_log_hint(path: &std::path::Path) -> Vec<speedrun_core::ObjectId> {
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .take(LOG_HINT_MAX)
        .map_while(|line| speedrun_core::ObjectId::from_hex(line).ok())
        .collect()
}

pub(crate) fn write_log_hint(path: &std::path::Path, ids: &[speedrun_core::ObjectId]) {
    let mut text = String::with_capacity(ids.len() * 65);
    for id in ids {
        text.push_str(&id.to_hex());
        text.push('\n');
    }
    let tmp = path.with_extension(format!("tmp{}", std::process::id()));
    // A read-only repository still logs: the hint is only a speed-up.
    if std::fs::write(&tmp, text).is_err() || std::fs::rename(&tmp, path).is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
}

/// Read `ids`' object files on a few threads so the walk, which must
/// go one parent at a time, finds them in the page cache. Every object
/// sits in its own fanout directory, so on a cold cache each is a disk
/// round trip of its own.
pub(crate) fn warm_objects(store: &FsStore, ids: &[speedrun_core::ObjectId]) {
    if ids.len() < 2 {
        return;
    }
    let paths: Vec<PathBuf> = ids.iter().map(|id| store.path_for(id)).collect();
    let workers = paths.len().min(8);
    std::thread::scope(|scope| {
        for w in 0..workers {
            let paths = &paths;
            scope.spawn(move || {
                for path in paths.iter().skip(w).step_by(workers) {
                    let _ = std::fs::read(path);
                }
            });
        }
    });
}
