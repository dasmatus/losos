//! A fast-forward checkout that touches only the files that changed.

use super::safe_path::CheckoutPath;
use super::{ChangedPaths, FsStore, Repo, StatCacheFile, StatEntry, StatOf};
use crate::error::Result;
use speedrun_core::hash::ObjectId;
use speedrun_core::tree::ChangeKind;
use std::collections::BTreeSet;
use std::fs;

impl Repo {
    /// Move a worktree that is exactly `from` to `to` by the paths that
    /// differ alone: they are removed or written, and the stat cache keeps
    /// every other entry, instead of every file of `to` being listed,
    /// stat'ed and compared. False (nothing done) where submodules are in
    /// play; the caller then checks out in full.
    pub(crate) fn checkout_delta(
        &self,
        store: &mut FsStore,
        from: ObjectId,
        to: ObjectId,
    ) -> Result<bool> {
        use speedrun_core::object::Mode;
        if self.root().join(".gitmodules").exists() {
            return Ok(false);
        }
        let changes = store.changed_paths(Some(from), Some(to))?;
        if changes.iter().any(|c| c.new_mode() == Some(Mode::Gitlink)) {
            return Ok(false);
        }
        for c in &changes {
            c.path().plain_checkout_path()?;
        }
        // Removals first, so a file that becomes a directory is gone
        // before anything is written under its name.
        let gone = changes.iter().filter(|c| *c.kind() == ChangeKind::Deleted);
        for c in gone.filter(|c| self.inside_real_dirs(c.path())) {
            let dest = self.root().join(c.path());
            if fs::symlink_metadata(&dest).is_ok_and(|md| !md.is_dir()) {
                fs::remove_file(&dest)?;
            }
            let mut dir = dest.parent();
            while let Some(d) = dir.filter(|d| *d != *self.root()) {
                if fs::remove_dir(d).is_err() {
                    break;
                }
                dir = d.parent();
            }
        }
        let mut checked = BTreeSet::new();
        for c in &changes {
            let (Some(blob), Some(mode)) = (c.new(), c.new_mode()) else {
                continue;
            };
            self.real_dirs_to(c.path(), &mut checked)?;
            self.write_checkout_file(store, c.path(), mode, blob, None)?;
        }
        let cache_path = self.meta_dir(self.workspace()).join("stat-cache");
        let mut cache = cache_path.load_stat_cache();
        for c in &changes {
            cache.entries_mut().remove(c.path());
            let Some(blob) = c.new() else { continue };
            if let Ok(md) = fs::symlink_metadata(self.root().join(c.path())) {
                let (size, mtime_ns, mode) = md.stat_of(md.file_type().is_symlink())?;
                cache.entries_mut().insert(
                    c.path().clone(),
                    StatEntry::build()
                        .size(size)
                        .mtime_ns(mtime_ns)
                        .mode(mode)
                        .blob(blob)
                        .done(),
                );
            }
        }
        // The cache matched `from` exactly, so it now matches `to`.
        let tree = cache.tree().filter(|t| *t == from).map(|_| to);
        cache_path.save_stat_cache(cache.entries(), tree)?;
        Ok(true)
    }
}
