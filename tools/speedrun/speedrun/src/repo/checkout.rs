//! Checking a tree out into the worktree, skipping files already right.

use super::*;
use crate::error::Result;
use speedrun_core::hash::ObjectId;
use speedrun_core::object::{MODE_EXEC, MODE_SYMLINK};
use speedrun_core::tree::{flatten_root, FileMap};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

pub fn checkout_tree(
    repo: &Repo,
    store: &mut FsStore,
    tree: ObjectId,
    previous: Option<&FileMap>,
    jobs: usize,
) -> Result<()> {
    checkout_tree_ex(repo, store, tree, previous, true, jobs, None)
}

/// Blob -> first materialised path, for reflink checkouts: built
/// from one workspace's tree after it is checked out, then every
/// other workspace's identical blobs clone from those files
/// (copy_file_range reflink where the filesystem supports it,
/// plain copy elsewhere — either way no chunk reassembly).
pub fn reflink_registry(
    store: &mut FsStore,
    root: &Path,
    tree: ObjectId,
) -> Result<BTreeMap<ObjectId, PathBuf>> {
    let files = flatten_root(store, &tree)?;
    let mut map = BTreeMap::new();
    for (path, (mode, blob)) in &files {
        if *mode != MODE_SYMLINK && *mode != speedrun_core::object::MODE_GITLINK {
            map.entry(*blob).or_insert_with(|| root.join(path));
        }
    }
    Ok(map)
}

/// Checkout with a seeded/skipping stat cache: a file whose on-disk
/// stat still matches the cache entry for the target blob is left
/// alone entirely (the small-delta pull/merge case), and every
/// written file's fresh stat is recorded so the next snapshot is a
/// stat walk instead of a full rehash. `seed = false` (cache-get
/// into arbitrary destinations) keeps the old delete-the-cache
/// behaviour: the cache is keyed by workspace, not by destination.
/// Writes fan out over `jobs` workers (each with its own store
/// handle); skip-checks stay serial and cheap.
pub fn checkout_tree_ex(
    repo: &Repo,
    store: &mut FsStore,
    tree: ObjectId,
    previous: Option<&FileMap>,
    seed: bool,
    jobs: usize,
    reflink: Option<&BTreeMap<ObjectId, PathBuf>>,
) -> Result<()> {
    let target = flatten_root(store, &tree)?;
    if let Some(prev) = previous {
        remove_dropped(repo, prev, &target);
    }
    let cache_path = repo.meta_dir(&repo.workspace).join("stat-cache");
    let old_cache = if seed {
        load_stat_cache(&cache_path).entries
    } else {
        BTreeMap::new()
    };
    let mut new_cache: BTreeMap<String, StatEntry> = BTreeMap::new();
    let todo = files_to_write(repo, &target, seed.then_some(&old_cache), &mut new_cache)?;
    make_parents(repo, &todo)?;
    let new_cache = write_files(repo, store, &todo, seed, jobs, reflink, new_cache)?;
    if seed {
        if new_cache != old_cache {
            save_stat_cache(&cache_path, &new_cache, None)?;
        }
    } else {
        let _ = fs::remove_file(&cache_path);
    }
    Ok(())
}

/// Delete the files `prev` had and `target` lacks, then every directory
/// they leave empty, deepest first.
pub(crate) fn remove_dropped(repo: &Repo, prev: &FileMap, target: &FileMap) {
    let mut dead: BTreeSet<PathBuf> = BTreeSet::new();
    for path in prev.keys() {
        if target.contains_key(path) {
            continue;
        }
        let dest = repo.root.join(path);
        if let Ok(md) = fs::symlink_metadata(&dest) {
            if !md.is_dir() {
                let _ = fs::remove_file(&dest);
            }
        }
        let mut anc = Path::new(path).parent().map(|p| p.to_path_buf());
        while let Some(d) = anc {
            if d.as_os_str().is_empty() {
                break;
            }
            anc = d.parent().map(|p| p.to_path_buf());
            dead.insert(d);
        }
    }
    let mut dirs: Vec<PathBuf> = dead.into_iter().collect();
    dirs.sort_by_key(|d| std::cmp::Reverse(d.components().count()));
    for d in dirs {
        let _ = fs::remove_dir(repo.root.join(d));
    }
}

pub(crate) fn perm_of(mode: u32) -> fs::Permissions {
    fs::Permissions::from_mode(if mode == MODE_EXEC { 0o755 } else { 0o644 })
}

/// Phase 1 (serial): decide skips with one lstat per file. A file whose
/// stat still matches the cache entry for its target blob is left alone
/// (a mode-only change is fixed in place); everything else is returned.
pub(crate) fn files_to_write(
    repo: &Repo,
    target: &FileMap,
    old_cache: Option<&BTreeMap<String, StatEntry>>,
    new_cache: &mut BTreeMap<String, StatEntry>,
) -> Result<Vec<(String, u32, ObjectId)>> {
    let mut todo: Vec<(String, u32, ObjectId)> = Vec::new();
    for (path, &(mode, blob)) in target {
        let cached = old_cache.and_then(|o| o.get(path));
        let kept = match cached {
            Some(c) if c.blob == blob => kept_in_place(&repo.root.join(path), c, mode)?,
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

/// The cache entry for `dest` when the file on disk already holds the
/// entry's blob (same size and mtime): as it is, or after only its
/// exec bit was set to `mode`. None when it must be written.
pub(crate) fn kept_in_place(dest: &Path, c: &StatEntry, mode: u32) -> Result<Option<StatEntry>> {
    let Ok(md) = fs::symlink_metadata(dest) else {
        return Ok(None);
    };
    let disk_link = md.file_type().is_symlink();
    let Ok((size, mtime_ns, dmode)) = stat_of(&md, disk_link) else {
        return Ok(None);
    };
    if size != c.size || mtime_ns != c.mtime_ns {
        return Ok(None);
    }
    if dmode == mode {
        return Ok(Some(c.clone()));
    }
    if disk_link || mode == MODE_SYMLINK || mode == speedrun_core::object::MODE_GITLINK {
        return Ok(None);
    }
    fs::set_permissions(dest, perm_of(mode))?;
    Ok(Some(StatEntry { mode, ..c.clone() }))
}

/// Parent directories once, serially, before any worker writes.
pub(crate) fn make_parents(repo: &Repo, todo: &[(String, u32, ObjectId)]) -> Result<()> {
    let mut parents: BTreeSet<PathBuf> = BTreeSet::new();
    for (path, _, _) in todo {
        if let Some(parent) = Path::new(path).parent() {
            if !parent.as_os_str().is_empty() {
                parents.insert(parent.to_path_buf());
            }
        }
    }
    for parent in parents {
        fs::create_dir_all(repo.root.join(parent))?;
    }
    Ok(())
}
