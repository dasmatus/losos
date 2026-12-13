//! The heavy artifact cache.
//!
//! Three layers, all inside the repo's own `.speedrun/` (ignored by
//! snapshots, shared by every workspace):
//!
//! * **Check cache** (in `checkrun`): green results keyed by the
//!   exact blob ids they covered, plus tool versions — a rerun on
//!   unchanged inputs replays the output instead of re-running.
//! * **Cargo target dirs** (in `checkrun`): one persistent
//!   `CARGO_TARGET_DIR` per package, so compiled dependencies
//!   survive across runs, workspaces and checkouts; `sccache` is
//!   used as `RUSTC_WRAPPER` when present.
//! * **Generic artifact cache** (here): any directory —
//!   `node_modules`, a build tree, a venv — stored as a tree in the
//!   chunked object store under a caller-supplied key, pinned by a
//!   ref so `gc` keeps it. Identical contents dedup at chunk level
//!   for free, which is most of the point of speedrun's store.
//!
//! Keys are the caller's responsibility in the generic layer and
//! mechanical in the check layer. `cache key` hashes files or stdin
//! so a script can key on a lockfile: `cache put nm --key
//! "$(speedrun cache key bun.lock)" node_modules`.

use std::fs;
use std::io::{BufRead as _, BufReader};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use speedrun_core::hash::ObjectId;
use speedrun_core::object::{MODE_EXEC, MODE_FILE, MODE_SYMLINK};
use speedrun_core::store::{blob_from_data, Store};
use speedrun_core::sync::reachable_tree;
use speedrun_core::tree::{build_tree, FileMap};

use crate::error::{Fail, Result};
use crate::repo::{checkout_tree_ex, valid_workspace_name, FsStore, Repo};

pub fn key_id(material: &str) -> String {
    ObjectId::from_bytes(material.as_bytes()).to_hex()
}

/// `cache key [FILE...]`: hash stdin, or the named files with their
/// paths, so scripts can build a lockfile-identity key.
pub fn key_from_files(files: &[PathBuf]) -> Result<String> {
    let mut hasher = ObjectId::hasher();
    if files.is_empty() {
        let stdin = std::io::stdin();
        let mut reader = std::io::BufReader::new(stdin.lock());
        loop {
            let buf = reader.fill_buf()?;
            if buf.is_empty() {
                break;
            }
            let n = buf.len();
            hasher.update(buf);
            reader.consume(n);
        }
        return Ok(hasher.finalize().to_hex());
    }
    for f in files {
        let len = fs::metadata(f)?.len();
        hasher.update(f.to_string_lossy().as_bytes());
        hasher.update(&len.to_be_bytes());
        let mut reader = BufReader::new(fs::File::open(f)?);
        loop {
            let buf = reader.fill_buf()?;
            if buf.is_empty() {
                break;
            }
            let n = buf.len();
            hasher.update(buf);
            reader.consume(n);
        }
    }
    Ok(hasher.finalize().to_hex())
}

fn ref_dir(repo: &Repo, name: &str) -> PathBuf {
    repo.common.join("refs/artifacts").join(name)
}

fn check_name(name: &str) -> Result<()> {
    // Artifact names are single path components, like workspaces.
    valid_workspace_name(name).map_err(|_| {
        Fail::new(
            "speedrun::bad-artifact-name",
            format!("invalid artifact name {name:?}"),
        )
        .help("use letters, digits, '-', '_' or '.' ('main' is reserved for workspaces)")
    })
}

pub fn artifact_trees(repo: &Repo) -> Vec<(String, String, speedrun_core::ObjectId)> {
    let mut out = Vec::new();
    let root = repo.common.join("refs/artifacts");
    let Ok(names) = fs::read_dir(&root) else {
        return out;
    };
    for name_entry in names.flatten() {
        let name = name_entry.file_name().to_string_lossy().into_owned();
        let Ok(keys) = fs::read_dir(name_entry.path()) else {
            continue;
        };
        for key_entry in keys.flatten() {
            let key = key_entry.file_name().to_string_lossy().into_owned();
            if let Ok(text) = fs::read_to_string(key_entry.path()) {
                if let Ok(id) = ObjectId::from_hex(text.trim()) {
                    out.push((name.clone(), key, id));
                }
            }
        }
    }
    out.sort();
    out
}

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
            println!("cached {} {} (already stored)", name, &key[..12]);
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
    println!(
        "cached {} {} ({} file(s), tree {})",
        name,
        &key[..12],
        files.len(),
        tree.short()
    );
    Ok(())
}

pub fn get(
    repo: &Repo,
    store: &mut FsStore,
    name: &str,
    key_material: Option<&str>,
    latest: bool,
    dest: &Path,
) -> Result<()> {
    check_name(name)?;
    let dir = ref_dir(repo, name);
    let key = if latest {
        let mut best: Option<(SystemTime, String)> = None;
        if let Ok(rd) = fs::read_dir(&dir) {
            for e in rd.flatten() {
                let mtime = e
                    .metadata()
                    .and_then(|m| m.modified())
                    .unwrap_or(UNIX_EPOCH);
                let cand = e.file_name().to_string_lossy().into_owned();
                if best.as_ref().is_none_or(|(t, _)| mtime >= *t) {
                    best = Some((mtime, cand));
                }
            }
        }
        match best {
            Some((_, k)) => k,
            None => {
                return Err(Fail::new(
                    "speedrun::cache-miss",
                    format!("no cached artifact named {name:?}"),
                ))
            }
        }
    } else {
        let material = key_material.ok_or_else(|| {
            Fail::new("speedrun::cache-get", "pass --key or --latest")
                .help("`speedrun cache get NAME --key <material> DEST` or `--latest`")
        })?;
        key_id(material)
    };
    let tree_text = fs::read_to_string(dir.join(&key)).map_err(|_| {
        Fail::new(
            "speedrun::cache-miss",
            format!("no cached artifact {name:?} for the given key"),
        )
        .help("store it first with `speedrun cache put`, or check the key material")
    })?;
    let tree = ObjectId::from_hex(tree_text.trim())?;
    fs::create_dir_all(dest)?;
    let view = Repo {
        root: dest.to_path_buf(),
        main_root: repo.main_root.clone(),
        common: repo.common.clone(),
        workspace: "cache-get".to_string(),
        is_main: false,
    };
    checkout_tree_ex(&view, store, tree, None, false, 1, None)?;
    println!("restored {name} {} into {}", &key[..12], dest.display());
    Ok(())
}

pub fn list(repo: &Repo, store: &mut FsStore) -> Result<()> {
    let trees = artifact_trees(repo);
    if trees.is_empty() {
        println!("no cached artifacts");
        return Ok(());
    }
    for (name, key, tree) in &trees {
        let reachable = reachable_tree(store, *tree)?;
        // Stored size is the encoded size by construction: stat,
        // don't read+decode+re-encode every object just to count.
        let bytes: u64 = reachable.iter().map(|id| store.object_len(id)).sum();
        println!(
            "{name} {} tree {} ({} object(s), {bytes} byte(s))",
            &key[..12],
            tree.short(),
            reachable.len()
        );
    }
    Ok(())
}

fn dir_stats(path: &Path) -> (usize, u64) {
    let mut count = 0usize;
    let mut total = 0u64;
    let Ok(rd) = fs::read_dir(path) else {
        return (0, 0);
    };
    for e in rd.flatten() {
        let p = e.path();
        if e.file_type().is_ok_and(|f| f.is_dir()) {
            let (c, b) = dir_stats(&p);
            count += c;
            total += b;
        } else if let Ok(m) = e.metadata() {
            count += 1;
            total += m.len();
        }
    }
    (count, total)
}

fn dir_bytes(path: &Path) -> u64 {
    dir_stats(path).1
}

pub fn stats(repo: &Repo) -> Result<()> {
    let objects = repo.common.join("objects");
    let (obj_count, obj_bytes) = dir_stats(&objects);
    println!("object store: {obj_count} object(s), {obj_bytes} byte(s)");
    let checks = repo.common.join("cache/check-cache");
    let per_key = fs::read_dir(repo.common.join("cache/checks"))
        .map(|d| {
            d.flatten()
                .filter(|e| !e.file_name().to_string_lossy().starts_with('.'))
                .count()
        })
        .unwrap_or(0);
    let legacy = fs::read_to_string(&checks)
        .map(|t| t.lines().count())
        .unwrap_or(0);
    let entries = per_key + legacy;
    println!(
        "check cache: {entries} entr(ies), {} byte(s) of outputs",
        dir_bytes(&repo.common.join("cache/check-outputs"))
    );
    let cargo = repo.common.join("cache/cargo");
    let cargo_dirs = fs::read_dir(&cargo)
        .map(|d| d.flatten().count())
        .unwrap_or(0);
    println!(
        "cargo target cache: {cargo_dirs} package dir(s), {} byte(s)",
        dir_bytes(&cargo)
    );
    println!("cached artifacts: {} entr(ies)", artifact_trees(repo).len());
    Ok(())
}

pub fn prune(repo: &Repo, max_age_days: u64) -> Result<()> {
    let cutoff_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
        .saturating_sub((max_age_days as u128) * 86_400_000);
    let mut removed_checks = 0usize;
    let mut remaining_keys: std::collections::HashSet<String> = std::collections::HashSet::new();
    // Per-key immutable entries: drop dated-expired files + outputs.
    // Each file is read exactly once.
    let checks_dir = repo.common.join("cache/checks");
    if let Ok(rd) = fs::read_dir(&checks_dir) {
        for e in rd.flatten() {
            let key = e.file_name().to_string_lossy().into_owned();
            if key.starts_with('.') {
                continue;
            }
            let text = fs::read_to_string(e.path()).unwrap_or_default();
            let mut fields = text.trim().splitn(2, '\t');
            let _job = fields.next();
            let ms_field = fields.next();
            let dated = ms_field.is_some();
            let fresh = ms_field
                .and_then(|s| s.trim().parse::<u128>().ok())
                .is_some_and(|ms| ms >= cutoff_ms);
            if dated && !fresh {
                let _ = fs::remove_file(e.path());
                let _ = fs::remove_file(
                    repo.common
                        .join("cache/check-outputs")
                        .join(format!("{key}.log")),
                );
                removed_checks += 1;
            } else {
                remaining_keys.insert(key);
            }
        }
    }
    // Expired artifact refs (objects become gc-eligible after the
    // gc grace period; prune only drops the pin).
    let mut removed_artifacts = 0usize;
    let refs_root = repo.common.join("refs/artifacts");
    if let Ok(names) = fs::read_dir(&refs_root) {
        for name_entry in names.flatten() {
            if let Ok(keys) = fs::read_dir(name_entry.path()) {
                for ke in keys.flatten() {
                    let old = ke
                        .metadata()
                        .and_then(|m| m.modified())
                        .ok()
                        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                        .map(|d| d.as_millis() < cutoff_ms)
                        .unwrap_or(false);
                    if old {
                        let _ = fs::remove_file(ke.path());
                        removed_artifacts += 1;
                    }
                }
            }
        }
    }
    let cache_path = repo.common.join("cache/check-cache");
    let mut removed_legacy = 0usize;
    if let Ok(text) = fs::read_to_string(&cache_path) {
        let mut kept: Vec<String> = Vec::new();
        for line in text.lines() {
            let mut f = line.split('\t');
            let key = f.next().unwrap_or("");
            let fresh = f
                .nth(1)
                .and_then(|s| s.parse::<u128>().ok())
                .is_some_and(|ms| ms >= cutoff_ms);
            // Undated legacy entries have no known age: keep them.
            // (field count >= 3 checked via remaining iterator above:
            // nth(1) consumed fields 2..3, so a Some here means dated
            // was already evaluated by the parse succeeding or not --
            // undated lines keep their key and are kept below.)
            let dated = line.split('\t').count() >= 3;
            if dated && !fresh {
                removed_legacy += 1;
                let _ = fs::remove_file(
                    repo.common
                        .join("cache/check-outputs")
                        .join(format!("{key}.log")),
                );
                continue;
            }
            remaining_keys.insert(key.to_string());
            kept.push(line.to_string());
        }
        removed_checks += removed_legacy;
        if removed_legacy > 0 {
            let tmp = cache_path.with_extension("tmp");
            fs::write(&tmp, kept.join("\n") + "\n")?;
            if let Some(par) = cache_path.parent() {
                let _ = fs::create_dir_all(par);
            }
            fs::rename(&tmp, &cache_path)?;
        }
    }
    // Orphaned outputs: logs whose check entry is gone (by prune or
    // by hand) otherwise accumulate forever.
    let mut removed_orphans = 0usize;
    let outputs_dir = repo.common.join("cache/check-outputs");
    if let Ok(rd) = fs::read_dir(&outputs_dir) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if let Some(stem) = name.strip_suffix(".log") {
                if !remaining_keys.contains(stem) {
                    let _ = fs::remove_file(e.path());
                    removed_orphans += 1;
                }
            }
        }
    }
    let mut removed_cargo = 0usize;
    let cargo = repo.common.join("cache/cargo");
    if let Ok(rd) = fs::read_dir(&cargo) {
        for e in rd.flatten() {
            let old = e
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_millis() < cutoff_ms)
                .unwrap_or(false);
            if old && e.path().is_dir() {
                let _ = fs::remove_dir_all(e.path());
                removed_cargo += 1;
            }
        }
    }
    println!(
        "pruned {removed_checks} check entr(ies), {removed_cargo} cargo target dir(s), {removed_artifacts} artifact ref(s), {removed_orphans} orphaned output(s)"
    );
    Ok(())
}
