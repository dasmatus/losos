//! The walk a watcher's change list stands for: the stat cache's files as
//! they were, with only the folders around the changed paths read again.
//! It finds what a full walk finds, for a fraction of the reads.

use super::{KeysUnder, StatCache, WalkCtx, WalkEntry, WalkLevel, Walked, WorkTree};
use crate::error::Result;
use speedrun_core::names::NameSet;
use speedrun_core::object::Mode;
use std::collections::BTreeSet;

/// Root files that change what a walk keeps: a change to one walks all.
#[derive(Clone, Copy)]
pub(crate) enum WalkRule {
    SpeedrunIgnore,
    GitIgnore,
    GitModules,
}

impl NameSet for WalkRule {
    fn all() -> &'static [Self] {
        &[Self::SpeedrunIgnore, Self::GitIgnore, Self::GitModules]
    }

    fn name(self) -> &'static str {
        match self {
            Self::SpeedrunIgnore => ".speedrunignore",
            Self::GitIgnore => ".gitignore",
            Self::GitModules => ".gitmodules",
        }
    }
}

/// A path's folder in the worktree: `""` for the root.
trait Folder {
    fn folder(&self) -> &str;
}

impl Folder for str {
    fn folder(&self) -> &str {
        self.rsplit_once('/').map_or("", |(dir, _)| dir)
    }
}

impl StatCache {
    /// The walk for `changed`, or `None` when a full walk is the better
    /// (or the only right) way: no cache, a rule file changed, or most
    /// of the tree moved.
    pub(crate) fn walk_changed(
        &self,
        ctx: &WalkCtx,
        changed: &[String],
        workers: usize,
    ) -> Result<Option<Walked>> {
        if self.entries.is_empty()
            || changed.len() > self.entries.len() / 4 + 64
            || changed.iter().any(|p| WalkRule::contains(p))
        {
            return Ok(None);
        }
        let folders: BTreeSet<&str> = changed.iter().map(|p| p.folder()).collect();
        let mut out = Walked::default();
        let mut reread: BTreeSet<&str> = BTreeSet::new();
        let mut dropped: Vec<String> = Vec::new();
        let mut unread: BTreeSet<&str> = BTreeSet::new();
        for &dir in &folders {
            if !dir.is_empty() && !self.knows_folder(dir) {
                // A folder the cache holds no file below (new, or emptied
                // since): the read of its nearest known folder finds it,
                // so its top is walked here only when that one is not read.
                let top = self.unknown_top(dir);
                if !folders.contains(top.folder()) {
                    unread.insert(top);
                }
                continue;
            }
            let abs = ctx.root.join(dir);
            let subdirs = if abs.is_dir() {
                abs.collect_level(dir, ctx, &mut out)?
            } else {
                Vec::new()
            };
            reread.insert(dir);
            let present: BTreeSet<&str> = subdirs.iter().map(|(r, _)| r.as_str()).collect();
            for child in self.child_folders(dir) {
                if !present.contains(child.as_str()) {
                    dropped.push(format!("{child}/"));
                }
            }
            for (rel, sub) in &subdirs {
                if !self.knows_folder(rel) {
                    let more = sub.walk_tree(rel, ctx, workers)?;
                    out.files.extend(more.files);
                    out.gitlinks.extend(more.gitlinks);
                    out.held.extend(more.held);
                }
            }
        }
        for top in unread {
            let abs = ctx.root.join(top);
            if abs.is_dir() {
                let more = abs.walk_tree(top, ctx, workers)?;
                out.files.extend(more.files);
                out.gitlinks.extend(more.gitlinks);
                out.held.extend(more.held);
            }
        }
        for (rel, e) in &self.entries {
            if reread.contains(rel.folder()) || dropped.iter().any(|d| rel.starts_with(d.as_str()))
            {
                continue;
            }
            out.files.push(WalkEntry {
                rel: rel.clone(),
                stat: Some((e.size, e.mtime_ns, e.mode, e.mode == Mode::Symlink)),
            });
        }
        Ok(Some(out))
    }

    /// The highest folder above (or at) `dir` the cache holds no file below.
    fn unknown_top<'a>(&self, dir: &'a str) -> &'a str {
        let mut top = dir;
        while !top.folder().is_empty() && !self.knows_folder(top.folder()) {
            top = top.folder();
        }
        top
    }

    /// Whether the cache holds any file below folder `dir`.
    fn knows_folder(&self, dir: &str) -> bool {
        self.entries.has_key_under(&format!("{dir}/"))
    }

    /// The folders directly in `dir` that the cache holds files below.
    fn child_folders(&self, dir: &str) -> BTreeSet<String> {
        let prefix = if dir.is_empty() {
            String::new()
        } else {
            format!("{dir}/")
        };
        self.entries
            .range::<str, _>((
                std::ops::Bound::Included(prefix.as_str()),
                std::ops::Bound::Unbounded,
            ))
            .take_while(|(k, _)| k.starts_with(prefix.as_str()))
            .filter_map(|(k, _)| {
                let rest = &k[prefix.len()..];
                rest.split_once('/')
                    .map(|(child, _)| format!("{prefix}{child}"))
            })
            .collect()
    }
}
