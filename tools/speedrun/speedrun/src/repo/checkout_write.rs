//! Writing checked-out files, on several threads when there are many.

use super::{FsStore, Objects, Repo, StatEntry, StatOf};
use crate::error::{Fail, Result};
use speedrun_core::hash::ObjectId;
use speedrun_core::object::{Mode, Object};
use speedrun_core::store::Store;
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

impl Repo {
    /// Write one file of a checkout (removal of whatever sits there,
    /// then stream the blob's chunks straight to disk).
    pub(crate) fn write_checkout_file<S: Store>(
        &self,
        store: &mut S,
        path: &str,
        mode: Mode,
        blob: ObjectId,
        reflink: Option<&BTreeMap<ObjectId, PathBuf>>,
    ) -> Result<()> {
        use std::io::Write as _;
        let dest = self.root().join(path);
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
        if mode == Mode::Gitlink {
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
        if mode != Mode::Symlink && mode != Mode::Gitlink {
            if let Some(src) = reflink.and_then(|m| m.get(&blob)) {
                if src != &dest && src.exists() {
                    let copied = fs::copy(src, &dest).is_ok();
                    if copied {
                        let m = if mode == Mode::Exec { 0o755 } else { 0o644 };
                        fs::set_permissions(&dest, fs::Permissions::from_mode(m))?;
                        return Ok(());
                    }
                    let _ = fs::remove_file(&dest);
                }
            }
        }
        if mode == Mode::Symlink {
            let data = store.blob_bytes(&blob)?;
            let target_text = String::from_utf8_lossy(&data).into_owned();
            std::os::unix::fs::symlink(&target_text, &dest)?;
        } else {
            let mut f = fs::File::create(&dest)?;
            for chunk_id in store.blob_chunks(&blob)? {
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
            let m = if mode == Mode::Exec { 0o755 } else { 0o644 };
            fs::set_permissions(&dest, fs::Permissions::from_mode(m))?;
        }
        Ok(())
    }

    /// Record a just-written file's fresh stat, so the next snapshot is a
    /// stat walk instead of a full rehash.
    pub(crate) fn seed_one(
        &self,
        path: &str,
        mode: Mode,
        blob: ObjectId,
        cache: &mut BTreeMap<String, StatEntry>,
    ) {
        let dest = self.root().join(path);
        if let Ok(md) = fs::symlink_metadata(&dest) {
            if let Ok((size, mtime_ns, _)) = md.stat_of(mode == Mode::Symlink) {
                cache.insert(
                    path.to_string(),
                    StatEntry::build()
                        .size(size)
                        .mtime_ns(mtime_ns)
                        .mode(mode)
                        .blob(blob)
                        .done(),
                );
            }
        }
    }

    /// Phase 2: write the todo files, fanned out over `jobs` workers (each
    /// with its own store handle) when there are enough of them.
    pub(crate) fn write_files(
        &self,
        store: &mut FsStore,
        todo: &[(String, Mode, ObjectId)],
        seed: bool,
        jobs: usize,
        reflink: Option<&BTreeMap<ObjectId, PathBuf>>,
        mut new_cache: BTreeMap<String, StatEntry>,
    ) -> Result<BTreeMap<String, StatEntry>> {
        if jobs <= 1 || todo.len() < 32 {
            for (path, mode, blob) in todo {
                self.write_checkout_file(store, path, *mode, *blob, reflink)?;
                if seed {
                    self.seed_one(path, *mode, *blob, &mut new_cache);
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
                        let mut mine = FsStore::new(self.common());
                        loop {
                            if failed.load(Ordering::SeqCst) {
                                break;
                            }
                            let i = next.fetch_add(1, Ordering::SeqCst);
                            if i >= todo.len() {
                                break;
                            }
                            let (path, mode, blob) = &todo[i];
                            match self.write_checkout_file(&mut mine, path, *mode, *blob, reflink) {
                                Ok(()) => {
                                    if seed {
                                        if let Ok(mut c) = cache.lock() {
                                            self.seed_one(path, *mode, *blob, &mut c);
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
            new_cache = cache
                .into_inner()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }
        Ok(new_cache)
    }
}
