//! Checking a tree out into the worktree, skipping files already right.

use super::safe_path::CheckoutPath;
use super::{FlattenTree, FsStore, Repo, StatCacheFile, StatEntry, StatOf};
use crate::error::Result;
use speedrun_core::hash::ObjectId;
use speedrun_core::object::Mode;
use speedrun_core::tree::FileMap;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

impl Repo {
    pub(crate) fn checkout_tree(
        &self,
        store: &mut FsStore,
        tree: ObjectId,
        previous: Option<&FileMap>,
        jobs: usize,
    ) -> Result<()> {
        self.checkout_tree_ex(store, tree, previous, true, jobs, None)
    }

    /// Check `tree` out: a file whose stat still matches the cache for its
    /// blob is left alone, and written files' stats are recorded so the next
    /// snapshot is a stat walk. `seed = false` (cache get into any folder)
    /// drops the cache instead. Writes fan out over `jobs` workers.
    pub(crate) fn checkout_tree_ex(
        &self,
        store: &mut FsStore,
        tree: ObjectId,
        previous: Option<&FileMap>,
        seed: bool,
        jobs: usize,
        reflink: Option<&BTreeMap<ObjectId, PathBuf>>,
    ) -> Result<()> {
        let target = store.flatten_root(&tree)?;
        if let Some(prev) = previous {
            for path in target.keys() {
                path.plain_checkout_path()?;
            }
            self.remove_dropped(prev, &target);
        }
        let cache_path = self.meta_dir(self.workspace()).join("stat-cache");
        let old_cache = if seed {
            cache_path.load_stat_cache().into_entries()
        } else {
            BTreeMap::new()
        };
        let mut new_cache: BTreeMap<String, StatEntry> = BTreeMap::new();
        let todo = self.files_to_write(&target, seed.then_some(&old_cache), &mut new_cache)?;
        self.make_parents(&todo)?;
        let new_cache = self.write_files(store, &todo, seed, jobs, reflink, new_cache)?;
        if seed {
            if new_cache != old_cache {
                cache_path.save_stat_cache(&new_cache, None)?;
            }
        } else {
            let _ = fs::remove_file(&cache_path);
        }
        Ok(())
    }

    /// Delete the files `prev` had and `target` lacks, then every directory
    /// they leave empty, deepest first.
    pub(crate) fn remove_dropped(&self, prev: &FileMap, target: &FileMap) {
        let mut dead: BTreeSet<PathBuf> = BTreeSet::new();
        for path in prev.keys() {
            if target.contains_key(path) || !self.inside_real_dirs(path) {
                continue;
            }
            let dest = self.root().join(path);
            if let Ok(md) = fs::symlink_metadata(&dest) {
                if !md.is_dir() {
                    let _ = fs::remove_file(&dest);
                }
            }
            let mut anc = Path::new(path).parent().map(std::path::Path::to_path_buf);
            while let Some(d) = anc {
                if d.as_os_str().is_empty() {
                    break;
                }
                anc = d.parent().map(std::path::Path::to_path_buf);
                dead.insert(d);
            }
        }
        let mut dirs: Vec<PathBuf> = dead.into_iter().collect();
        dirs.sort_by_key(|d| std::cmp::Reverse(d.components().count()));
        for d in dirs {
            let _ = fs::remove_dir(self.root().join(d));
        }
    }

    /// Phase 1 (serial): decide skips with one lstat per file. A file whose
    /// stat still matches the cache entry for its target blob is left alone
    /// (a mode-only change is fixed in place); everything else is returned.
    pub(crate) fn files_to_write(
        &self,
        target: &FileMap,
        old_cache: Option<&BTreeMap<String, StatEntry>>,
        new_cache: &mut BTreeMap<String, StatEntry>,
    ) -> Result<Vec<(String, Mode, ObjectId)>> {
        let mut todo: Vec<(String, Mode, ObjectId)> = Vec::new();
        for (path, &(mode, blob)) in target {
            let cached = old_cache.and_then(|o| o.get(path));
            let kept = match cached {
                Some(c) if c.blob() == blob => self.root().join(path).kept_in_place(c, mode)?,
                _ => None,
            };
            match kept {
                Some(entry) => {
                    new_cache.insert(path.clone(), entry);
                }
                None => todo.push((path.clone(), mode, blob)),
            }
        }
        Ok(todo)
    }

    /// Parent directories once, serially, before any worker writes; each
    /// path is checked to stay inside the worktree through real folders.
    pub(crate) fn make_parents(&self, todo: &[(String, Mode, ObjectId)]) -> Result<()> {
        let mut checked: BTreeSet<PathBuf> = BTreeSet::new();
        for (path, _, _) in todo {
            self.real_dirs_to(path, &mut checked)?;
        }
        Ok(())
    }
}

impl FsStore {
    /// Blob -> first materialised path, for reflink checkouts: built
    /// from one workspace's tree after it is checked out, then every
    /// other workspace's identical blobs clone from those files
    /// (`copy_file_range` reflink where the filesystem supports it,
    /// plain copy elsewhere — either way no chunk reassembly).
    pub(crate) fn reflink_registry(
        &mut self,
        root: &Path,
        tree: ObjectId,
    ) -> Result<BTreeMap<ObjectId, PathBuf>> {
        let files = self.flatten_root(&tree)?;
        let mut map = BTreeMap::new();
        for (path, (mode, blob)) in &files {
            if *mode != Mode::Symlink && *mode != Mode::Gitlink {
                map.entry(*blob).or_insert_with(|| root.join(path));
            }
        }
        Ok(map)
    }
}

pub(crate) trait ModePermissions {
    fn permissions(self) -> fs::Permissions;
}

impl ModePermissions for Mode {
    fn permissions(self) -> fs::Permissions {
        fs::Permissions::from_mode(if self == Mode::Exec { 0o755 } else { 0o644 })
    }
}

pub(crate) trait KeptInPlace {
    /// The cache entry for `dest` when the file on disk already holds the
    /// entry's blob (same size and mtime): as it is, or after only its
    /// exec bit was set to `mode`. None when it must be written.
    fn kept_in_place(&self, c: &StatEntry, mode: Mode) -> Result<Option<StatEntry>>;
}

impl KeptInPlace for std::path::Path {
    fn kept_in_place(&self, c: &StatEntry, mode: Mode) -> Result<Option<StatEntry>> {
        let Ok(md) = fs::symlink_metadata(self) else {
            return Ok(None);
        };
        let disk_link = md.file_type().is_symlink();
        let Ok((size, mtime_ns, dmode)) = md.stat_of(disk_link) else {
            return Ok(None);
        };
        if size != c.size() || mtime_ns != c.mtime_ns() {
            return Ok(None);
        }
        if dmode == mode {
            return Ok(Some(c.clone()));
        }
        if disk_link || mode == Mode::Symlink || mode == Mode::Gitlink {
            return Ok(None);
        }
        fs::set_permissions(self, mode.permissions())?;
        Ok(Some(c.clone().with_mode(mode)))
    }
}
