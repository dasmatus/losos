//! The watcher's event thread: inotify on every folder of the worktree,
//! each event noted in the record by its path.

use super::changes::Changes;
use inotify::{EventMask, Inotify, WatchDescriptor, WatchMask, Watches};
use std::collections::HashMap;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex, PoisonError};

/// One worktree's watcher: its record, and the signal that it moved.
#[derive(losos_fields::Fields)]
#[fields(get(cookies, record, seen), edit(cookies), build)]
pub(crate) struct Watcher {
    root: PathBuf,
    cookies: PathBuf,
    record: Mutex<Changes>,
    seen: Condvar,
}

/// The folders watched, by descriptor, with their paths in the worktree.
struct Folders {
    set: Watches,
    paths: HashMap<WatchDescriptor, String>,
}

/// Names a folder event never counts: speedrun's own folders at the root.
#[derive(Clone, Copy)]
enum Unwatched {
    Meta,
    Workspaces,
    Git,
}

impl Unwatched {
    fn holds(rel_dir: &str, name: &str) -> bool {
        [Self::Meta, Self::Workspaces, Self::Git]
            .iter()
            .any(|u| match u {
                Self::Meta => rel_dir.is_empty() && name == ".speedrun",
                Self::Workspaces => rel_dir.is_empty() && name == ".workspaces",
                Self::Git => name == ".git",
            })
    }
}

impl Watcher {
    /// Watch the worktree and note events until the inotify read fails.
    pub(crate) fn run_events(&self, mut inotify: Inotify) -> std::io::Result<()> {
        let mut folders = Folders {
            set: inotify.watches(),
            paths: HashMap::new(),
        };
        let cookie_wd = folders.set.add(&self.cookies, WatchMask::CREATE)?;
        {
            let mut record = self.record.lock().unwrap_or_else(PoisonError::into_inner);
            folders.add_tree(&self.root, "", &mut record, false);
        }
        let mut buffer = vec![0u8; 64 * 1024];
        loop {
            let events = inotify.read_events_blocking(&mut buffer)?;
            let mut record = self.record.lock().unwrap_or_else(PoisonError::into_inner);
            for e in events {
                if e.mask.contains(EventMask::Q_OVERFLOW) {
                    record.lost();
                } else if e.wd == cookie_wd {
                    if let Some(name) = e.name {
                        record
                            .cookies_mut()
                            .insert(name.to_string_lossy().into_owned());
                    }
                } else {
                    folders.apply(&self.root, &e.wd, e.mask, e.name, &mut record);
                }
            }
            drop(record);
            self.seen.notify_all();
        }
    }
}

impl Folders {
    /// Watch `abs` (at `rel`) and every folder below it. With `report`,
    /// every path found is noted: it may have appeared before its watch.
    fn add_tree(&mut self, abs: &Path, rel: &str, record: &mut Changes, report: bool) {
        let mask = WatchMask::MODIFY
            | WatchMask::ATTRIB
            | WatchMask::CLOSE_WRITE
            | WatchMask::CREATE
            | WatchMask::DELETE
            | WatchMask::MOVED_FROM
            | WatchMask::MOVED_TO
            | WatchMask::DELETE_SELF
            | WatchMask::MOVE_SELF
            | WatchMask::DONT_FOLLOW
            | WatchMask::ONLYDIR
            | WatchMask::EXCL_UNLINK;
        match self.set.add(abs, mask) {
            Ok(wd) => {
                self.paths.insert(wd, rel.to_string());
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return,
            Err(_) => return record.lost(),
        }
        let Ok(entries) = fs::read_dir(abs) else {
            return;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if Unwatched::holds(rel, &name) {
                continue;
            }
            let child = Self::join(rel, &name);
            if report {
                record.note(child.clone());
            }
            if entry.file_type().is_ok_and(|t| t.is_dir()) {
                self.add_tree(&entry.path(), &child, record, report);
            }
        }
    }

    /// One event of a watched folder.
    fn apply(
        &mut self,
        root: &Path,
        wd: &WatchDescriptor,
        mask: EventMask,
        name: Option<&OsStr>,
        record: &mut Changes,
    ) {
        let Some(dir) = self.paths.get(wd).cloned() else {
            return;
        };
        if mask.contains(EventMask::IGNORED) {
            self.paths.remove(wd);
            return;
        }
        if mask.intersects(EventMask::DELETE_SELF | EventMask::MOVE_SELF) {
            if dir.is_empty() {
                record.lost();
            } else {
                record.note(dir);
            }
            return;
        }
        let Some(name) = name.map(|n| n.to_string_lossy().into_owned()) else {
            return;
        };
        if Unwatched::holds(&dir, &name) {
            return;
        }
        let rel = Self::join(&dir, &name);
        if mask.contains(EventMask::ISDIR) {
            if mask.intersects(EventMask::MOVED_FROM | EventMask::DELETE) {
                self.forget_under(&rel);
            }
            if mask.intersects(EventMask::CREATE | EventMask::MOVED_TO) {
                self.add_tree(&root.join(&rel), &rel, record, true);
            }
        }
        record.note(rel);
    }

    /// Stop watching `rel` and every folder below it: it moved or went.
    fn forget_under(&mut self, rel: &str) {
        let prefix = format!("{rel}/");
        let gone: Vec<WatchDescriptor> = self
            .paths
            .iter()
            .filter(|(_, p)| p.as_str() == rel || p.starts_with(&prefix))
            .map(|(wd, _)| wd.clone())
            .collect();
        for wd in gone {
            self.paths.remove(&wd);
            let _ = self.set.remove(wd);
        }
    }

    fn join(dir: &str, name: &str) -> String {
        if dir.is_empty() {
            name.to_string()
        } else {
            format!("{dir}/{name}")
        }
    }
}
