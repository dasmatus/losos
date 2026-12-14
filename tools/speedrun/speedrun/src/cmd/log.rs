//! log, with a read-ahead of the commits its last walk listed.

use crate::error::Result;
use crate::prelude::*;
use crate::repo::FsStore;
use crate::repo::Repo;
use std::collections::BTreeSet;
use std::path::PathBuf;

/// Most commits `log-hint` lists.
#[derive(Clone, Copy)]
pub(crate) enum LogHintLimit {
    Commits = 256,
}

pub(crate) trait LogHint {
    /// The commits the last `log` walked, newest first: only a list of
    /// files to read ahead, so a stale or broken one costs a few reads and
    /// never changes what `log` prints.
    fn read_log_hint(&self) -> Vec<speedrun_core::ObjectId>;

    fn write_log_hint(&self, ids: &[speedrun_core::ObjectId]);
}

impl LogHint for std::path::Path {
    fn read_log_hint(&self) -> Vec<speedrun_core::ObjectId> {
        std::fs::read_to_string(self)
            .unwrap_or_default()
            .lines()
            .take(LogHintLimit::Commits as usize)
            .map_while(|line| speedrun_core::ObjectId::from_hex(line).ok())
            .collect()
    }

    fn write_log_hint(&self, ids: &[speedrun_core::ObjectId]) {
        let mut text = String::with_capacity(ids.len() * 65);
        for id in ids {
            text.push_str(&id.to_hex());
            text.push('\n');
        }
        let tmp = self.with_extension(format!("tmp{}", std::process::id()));
        // A read-only repository still logs: the hint is only a speed-up.
        if std::fs::write(&tmp, text).is_err() || std::fs::rename(&tmp, self).is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
    }
}

impl FsStore {
    /// Read `ids`' object files on a few threads so the walk, which must
    /// go one parent at a time, finds them in the page cache. Every object
    /// sits in its own fanout directory, so on a cold cache each is a disk
    /// round trip of its own.
    pub(crate) fn warm_objects(&self, ids: &[speedrun_core::ObjectId]) {
        if ids.len() < 2 {
            return;
        }
        let paths: Vec<PathBuf> = ids.iter().map(|id| self.path_for(id)).collect();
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
}

impl Repo {
    /// History as recorded: like `git log`, log reads snapshots and never
    /// scans the worktree, so it costs the commits it prints. Pending edits
    /// are recorded by the next command that writes (status, snapshot,
    /// diff, sync).
    pub(crate) fn log(&self, store: &mut FsStore, limit: usize) -> Result<()> {
        let Some(head) = self.head_id()? else {
            out!("no snapshots yet in workspace '{}'", self.workspace);
            return Ok(());
        };
        let hint_path = self.meta_dir(&self.workspace).join("log-hint");
        let hint = hint_path.read_log_hint();
        let warm = if limit > 0 {
            limit.min(hint.len())
        } else {
            hint.len()
        };
        store.warm_objects(&hint[..warm]);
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
            let c = store.commit_of(&id)?;
            if walked.len() < (LogHintLimit::Commits as usize) {
                walked.push(id);
            }
            shown += 1;
            let first = c.message.lines().next().unwrap_or("");
            out!(
                "{} {} {}",
                id.short(),
                crate::repo::UnixSecs(c.time).format(),
                c.author
            );
            if c.parents.len() > 1 {
                let ps: Vec<String> = c
                    .parents
                    .iter()
                    .map(speedrun_core::ObjectId::short)
                    .collect();
                out!("  parents: {}", ps.join(", "));
            }
            out!("  {first}");
            for p in c.parents.iter().rev() {
                stack.push(*p);
            }
        }
        if !hint.starts_with(&walked) {
            hint_path.write_log_hint(&walked);
        }
        Ok(())
    }
}
