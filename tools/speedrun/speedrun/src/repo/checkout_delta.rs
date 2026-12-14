//! A fast-forward checkout that touches only the files that changed.

use super::*;
use crate::error::Result;
use speedrun_core::hash::ObjectId;
use speedrun_core::tree::{changed_paths, ChangeKind};
use std::fs;

/// Move a worktree that is exactly `from` to `to` by the paths that
/// differ alone: they are removed or written, and the stat cache keeps
/// every other entry, instead of every file of `to` being listed,
/// stat'ed and compared. False (nothing done) where submodules are in
/// play; the caller then checks out in full.
pub(crate) fn checkout_delta(
    repo: &Repo,
    store: &mut FsStore,
    from: ObjectId,
    to: ObjectId,
) -> Result<bool> {
    use speedrun_core::object::MODE_GITLINK;
    if repo.root.join(".gitmodules").exists() {
        return Ok(false);
    }
    let changes = changed_paths(store, Some(from), Some(to))?;
    if changes.iter().any(|c| c.new_mode == Some(MODE_GITLINK)) {
        return Ok(false);
    }
    // Removals first, so a file that becomes a directory is gone
    // before anything is written under its name.
    for c in changes.iter().filter(|c| c.kind == ChangeKind::Deleted) {
        let dest = repo.root.join(&c.path);
        if fs::symlink_metadata(&dest).is_ok_and(|md| !md.is_dir()) {
            fs::remove_file(&dest)?;
        }
        let mut dir = dest.parent();
        while let Some(d) = dir.filter(|d| *d != repo.root) {
            if fs::remove_dir(d).is_err() {
                break;
            }
            dir = d.parent();
        }
    }
    for c in &changes {
        let (Some(blob), Some(mode)) = (c.new, c.new_mode) else {
            continue;
        };
        if let Some(parent) = repo.root.join(&c.path).parent() {
            fs::create_dir_all(parent)?;
        }
        write_checkout_file(repo, store, &c.path, mode, blob, None)?;
    }
    let cache_path = repo.meta_dir(&repo.workspace).join("stat-cache");
    let mut cache = load_stat_cache(&cache_path);
    for c in &changes {
        cache.entries.remove(&c.path);
        let Some(blob) = c.new else { continue };
        if let Ok(md) = fs::symlink_metadata(repo.root.join(&c.path)) {
            let (size, mtime_ns, mode) = stat_of(&md, md.file_type().is_symlink())?;
            cache.entries.insert(
                c.path.clone(),
                StatEntry {
                    size,
                    mtime_ns,
                    mode,
                    blob,
                },
            );
        }
    }
    // The cache matched `from` exactly, so it now matches `to`.
    let tree = cache.tree.filter(|t| *t == from).map(|_| to);
    save_stat_cache(&cache_path, &cache.entries, tree)?;
    Ok(true)
}
