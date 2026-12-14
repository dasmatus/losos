//! `cache put`: a folder into the store under a key.

use std::fs;
use std::io::{BufRead as _, BufReader};
use std::path::{Path, PathBuf};

use speedrun_core::hash::ObjectId;
use speedrun_core::object::{MODE_EXEC, MODE_FILE, MODE_SYMLINK};
use speedrun_core::store::{blob_from_data, Store};
use speedrun_core::tree::{build_tree, FileMap};

use super::keys::{check_name, key_id, ref_dir};
use crate::error::{Fail, Result};
use crate::repo::{FsStore, Repo};

fn collect_path(rel: &str, abs: &Path, files: &mut FileMap, store: &mut FsStore) -> Result<()> {
    let md = fs::symlink_metadata(abs)?;
    if md.file_type().is_symlink() {
        let target = fs::read_link(abs)?;
        let data = target.as_os_str().to_string_lossy().into_owned();
        let id = blob_from_data(store, data.as_bytes())?;
        files.insert(rel.to_string(), (MODE_SYMLINK, id));
        return Ok(());
    }
    if md.is_dir() {
        let mut entries: Vec<_> = fs::read_dir(abs)?.flatten().collect();
        entries.sort_by_key(|e| e.file_name());
        for e in entries {
            let child_rel = format!("{rel}/{}", e.file_name().to_string_lossy());
            collect_path(&child_rel, &e.path(), files, store)?;
        }
        return Ok(());
    }
    if md.is_file() {
        // Streamed chunking: peak memory is O(chunk), and chunks
        // the store already has cost a probe, not a copy+write.
        let mut chunker = speedrun_core::chunk::Chunker::new();
        let mut ids: Vec<ObjectId> = Vec::new();
        let mut reader = BufReader::new(fs::File::open(abs)?);
        loop {
            let buf = reader.fill_buf()?;
            if buf.is_empty() {
                break;
            }
            let n = buf.len();
            ids.extend(chunker.feed(buf, |bytes| store.put_chunk(bytes))?);
            reader.consume(n);
        }
        ids.extend(chunker.finish(|bytes| store.put_chunk(bytes))?);
        let id = store.put(&speedrun_core::object::Object::Blob(ids))?;
        #[allow(unused_imports)]
        use std::os::unix::fs::MetadataExt;
        let mode = if md.mode() & 0o111 != 0 {
            MODE_EXEC
        } else {
            MODE_FILE
        };
        files.insert(rel.to_string(), (mode, id));
    }
    Ok(())
}

pub fn put(
    repo: &Repo,
    store: &mut FsStore,
    name: &str,
    key_material: &str,
    paths: &[PathBuf],
) -> Result<()> {
    check_name(name)?;
    if paths.is_empty() {
        return Err(Fail::new("speedrun::cache-put", "no paths given to cache"));
    }
    let cwd = std::env::current_dir()?;
    let mut files: FileMap = FileMap::new();
    for p in paths {
        let abs = if p.is_absolute() {
            p.clone()
        } else {
            cwd.join(p)
        };
        let rel = p
            .strip_prefix("./")
            .unwrap_or(p)
            .to_string_lossy()
            .trim_end_matches('/')
            .to_string();
        if rel.is_empty() || rel == "." || rel == ".speedrun" {
            // Caching "." means the tree root: collect its children.
            if abs.is_dir() {
                let mut entries: Vec<_> = fs::read_dir(&abs)?.flatten().collect();
                entries.sort_by_key(|e| e.file_name());
                for e in entries {
                    if e.file_name() == ".speedrun" {
                        continue;
                    }
                    collect_path(
                        &e.file_name().to_string_lossy(),
                        &e.path(),
                        &mut files,
                        store,
                    )?;
                }
                continue;
            }
            return Err(Fail::new(
                "speedrun::cache-put",
                format!("{} is not a file or directory", p.display()),
            ));
        }
        collect_path(&rel, &abs, &mut files, store)?;
    }
    let tree = build_tree(store, &files)?;
    let key = key_id(key_material);
    let dir = ref_dir(repo, name);
    // Write-once per key: the same key material must never silently
    // alias different content (a racing or mistaken put, or a mesh
    // replica diverging). Same tree is an idempotent re-put.
    if let Ok(existing) = fs::read_to_string(dir.join(&key)) {
        if existing.trim() == tree.to_hex() {
            out!("cached {} {} (already stored)", name, &key[..12]);
            return Ok(());
        }
        return Err(Fail::new(
            "speedrun::cache-put",
            format!("artifact {name:?} already stored under this key with different content"),
        )
        .help("choose new key material, or prune the old entry with `speedrun cache prune`"));
    }
    fs::create_dir_all(&dir)?;
    let tmp = dir.join(format!(".tmp{}", std::process::id()));
    fs::write(&tmp, format!("{}\n", tree.to_hex()))?;
    fs::rename(&tmp, dir.join(&key))?;
    out!(
        "cached {} {} ({} file(s), tree {})",
        name,
        &key[..12],
        files.len(),
        tree.short()
    );
    Ok(())
}
