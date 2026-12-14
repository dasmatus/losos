//! Writing checked-out files, on several threads when there are many.

use super::*;
use crate::error::{Fail, Result};
use speedrun_core::hash::ObjectId;
use speedrun_core::object::{Object, MODE_EXEC, MODE_SYMLINK};
use speedrun_core::store::{blob_bytes, blob_chunks, Store};
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

/// Write one file of a checkout (removal of whatever sits there,
/// then stream the blob's chunks straight to disk).
pub(crate) fn write_checkout_file(
    repo: &Repo,
    store: &mut FsStore,
    path: &str,
    mode: u32,
    blob: ObjectId,
    reflink: Option<&BTreeMap<ObjectId, PathBuf>>,
) -> Result<()> {
    use std::io::Write as _;
    let dest = repo.root.join(path);
    match fs::symlink_metadata(&dest) {
        Ok(md) if md.is_dir() && !md.file_type().is_symlink() => {
            // A directory where a file belongs (type change): only
            // an empty one may be replaced without asking.
            fs::remove_dir(&dest)?;
        }
        Ok(_) => {
            fs::remove_file(&dest)?;
        }
        Err(_) => {}
    }
    if mode == speedrun_core::object::MODE_GITLINK {
        // An uninitialised submodule: gitlink entries check out as
        // an empty directory, never as a file.
        fs::create_dir_all(&dest)?;
        return Ok(());
    }
    // Reflink fast path (regular files only): an identical blob
    // already materialised in another workspace is cloned with
    // fs::copy — copy_file_range reflinks on btrfs/ext4/xfs
    // (~µs/MiB, shared extents, CoW so edits stay isolated) and
    // falls back to a plain copy elsewhere. A failed copy removes
    // the partial dest and falls through to chunk streaming.
    if mode != MODE_SYMLINK && mode != speedrun_core::object::MODE_GITLINK {
        if let Some(src) = reflink.and_then(|m| m.get(&blob)) {
            if src != &dest && src.exists() {
                let copied = fs::copy(src, &dest).is_ok();
                if copied {
                    let m = if mode == MODE_EXEC { 0o755 } else { 0o644 };
                    fs::set_permissions(&dest, fs::Permissions::from_mode(m))?;
                    return Ok(());
                }
                let _ = fs::remove_file(&dest);
            }
        }
    }
    if mode == MODE_SYMLINK {
        let data = blob_bytes(store, &blob)?;
        let target_text = String::from_utf8_lossy(&data).into_owned();
        std::os::unix::fs::symlink(&target_text, &dest)?;
    } else {
        let mut f = fs::File::create(&dest)?;
        for chunk_id in blob_chunks(store, &blob)? {
            match store.get(&chunk_id)? {
                Some(Object::Chunk(bytes)) => f.write_all(&bytes)?,
                Some(other) => {
                    return Err(Fail::new(
                        "speedrun::store",
                        format!("expected a chunk, got {}", other.kind()),
                    ))
                }
                None => return Err(Fail::from(speedrun_core::Error::Missing(chunk_id))),
            }
        }
        drop(f);
        let m = if mode == MODE_EXEC { 0o755 } else { 0o644 };
        fs::set_permissions(&dest, fs::Permissions::from_mode(m))?;
    }
    Ok(())
}

/// Record a just-written file's fresh stat, so the next snapshot is a
/// stat walk instead of a full rehash.
pub(crate) fn seed_one(
    repo: &Repo,
    path: &str,
    mode: u32,
    blob: ObjectId,
    cache: &mut BTreeMap<String, StatEntry>,
) {
    let dest = repo.root.join(path);
    if let Ok(md) = fs::symlink_metadata(&dest) {
        if let Ok((size, mtime_ns, _)) = stat_of(&md, mode == MODE_SYMLINK) {
            cache.insert(
                path.to_string(),
                StatEntry {
                    size,
                    mtime_ns,
                    mode,
                    blob,
                },
            );
        }
    }
}

/// Phase 2: write the todo files, fanned out over `jobs` workers (each
/// with its own store handle) when there are enough of them.
#[allow(clippy::too_many_arguments)]
pub(crate) fn write_files(
    repo: &Repo,
    store: &mut FsStore,
    todo: &[(String, u32, ObjectId)],
    seed: bool,
    jobs: usize,
    reflink: Option<&BTreeMap<ObjectId, PathBuf>>,
    mut new_cache: BTreeMap<String, StatEntry>,
) -> Result<BTreeMap<String, StatEntry>> {
    if jobs <= 1 || todo.len() < 32 {
        for (path, mode, blob) in todo {
            write_checkout_file(repo, store, path, *mode, *blob, reflink)?;
            if seed {
                seed_one(repo, path, *mode, *blob, &mut new_cache);
            }
        }
    } else {
        use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
        use std::sync::Mutex;
        let next = AtomicUsize::new(0);
        let failed = AtomicBool::new(false);
        let err: Mutex<Option<String>> = Mutex::new(None);
        let cache: Mutex<BTreeMap<String, StatEntry>> = Mutex::new(new_cache);
        std::thread::scope(|s| {
            for _ in 0..jobs.min(todo.len()) {
                s.spawn(|| {
                    let mut mine = FsStore::new(&repo.common);
                    loop {
                        if failed.load(Ordering::SeqCst) {
                            break;
                        }
                        let i = next.fetch_add(1, Ordering::SeqCst);
                        if i >= todo.len() {
                            break;
                        }
                        let (path, mode, blob) = &todo[i];
                        match write_checkout_file(repo, &mut mine, path, *mode, *blob, reflink) {
                            Ok(()) => {
                                if seed {
                                    if let Ok(mut c) = cache.lock() {
                                        seed_one(repo, path, *mode, *blob, &mut c);
                                    }
                                }
                            }
                            Err(e) => {
                                if let Ok(mut slot) = err.lock() {
                                    if slot.is_none() {
                                        *slot = Some(e.to_string());
                                    }
                                }
                                failed.store(true, Ordering::SeqCst);
                                break;
                            }
                        }
                    }
                });
            }
        });
        if let Some(msg) = err.lock().ok().and_then(|g| g.clone()) {
            return Err(Fail::new("speedrun::checkout", msg));
        }
        new_cache = cache.into_inner().unwrap_or_else(|e| e.into_inner());
    }
    Ok(new_cache)
}
