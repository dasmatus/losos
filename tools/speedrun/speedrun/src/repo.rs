//! The on-disk layout and the std halves of snapshots.
//!
//! Layout (main workspace at a repository root):
//! ```text
//! .speedrun/                      the common dir: one object store
//!   objects/aa/bbcc…              every workspace shares these
//!   refs/workspaces/<name>        a workspace's snapshot head
//!   workspaces/<name>/            per-workspace stat + check caches
//! .workspaces/<name>/             a linked workspace's worktree…
//!   .speedrun                     …a pointer file at its root
//! ```
//! Auto-commit is lazy, on purpose: there is no watcher daemon
//! burning cycles on a laptop. The next speedrun invocation in a
//! workspace snapshots whatever changed since its last head — a
//! stat-cache hit makes that check a directory walk of `stat`s, not
//! a re-read of the tree.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use speedrun_core::chunk::chunk_data;
use speedrun_core::glob::matches_ignore;
use speedrun_core::hash::ObjectId;
use speedrun_core::merge::{has_conflict_markers, merge_text_with_markers, merge_trees};
use speedrun_core::object::{Commit, Object, MODE_EXEC, MODE_FILE, MODE_SYMLINK};
use speedrun_core::store::{blob_bytes, blob_chunks, Store};
use speedrun_core::sync::merge_base;
use speedrun_core::tree::{
    changed_paths, flatten_root, tree_objects, ChangeKind, FileMap, PathChange,
};
use tracing::{info, warn};

use crate::error::{Fail, Result};

pub struct Repo {
    /// The current workspace's worktree root.
    pub root: PathBuf,
    /// The main repository root (parent of the common dir).
    pub main_root: PathBuf,
    /// The `.speedrun` common dir holding the shared store.
    pub common: PathBuf,
    pub workspace: String,
    pub is_main: bool,
}

impl Repo {
    pub fn discover(start: &Path) -> Result<Repo> {
        let start = if start.is_absolute() {
            start.to_path_buf()
        } else {
            std::env::current_dir()?.join(start)
        };
        let mut dir: Option<&Path> = Some(&start);
        while let Some(d) = dir {
            let cand = d.join(".speedrun");
            // One stat per level: is_dir()/is_file() would each stat.
            let meta = fs::metadata(&cand).ok();
            if meta.as_ref().is_some_and(|m| m.is_dir()) {
                return Ok(Repo {
                    root: d.to_path_buf(),
                    main_root: d.to_path_buf(),
                    common: cand,
                    workspace: "main".to_string(),
                    is_main: true,
                });
            }
            if meta.as_ref().is_some_and(|m| m.is_file()) {
                let text = fs::read_to_string(&cand)?;
                let (mut common, mut ws) = (None, None);
                for line in text.lines() {
                    if let Some(v) = line.strip_prefix("speedrun-dir:") {
                        common = Some(PathBuf::from(v.trim()));
                    } else if let Some(v) = line.strip_prefix("workspace:") {
                        ws = Some(v.trim().to_string());
                    }
                }
                let (Some(common), Some(ws)) = (common, ws) else {
                    return Err(Fail::new(
                        "speedrun::bad-pointer",
                        format!("{} does not name a speedrun dir", cand.display()),
                    ));
                };
                let main_root = common.parent().unwrap_or(&common).to_path_buf();
                return Ok(Repo {
                    root: d.to_path_buf(),
                    main_root,
                    common,
                    workspace: ws,
                    is_main: false,
                });
            }
            dir = d.parent();
        }
        Err(Fail::not_a_repo())
    }

    pub fn store(&self) -> FsStore {
        FsStore::new(&self.common)
    }

    pub fn meta_dir(&self, workspace: &str) -> PathBuf {
        self.common.join("workspaces").join(workspace)
    }

    pub fn ref_path(&self, workspace: &str) -> PathBuf {
        self.common.join("refs/workspaces").join(workspace)
    }

    pub fn head_id(&self) -> Result<Option<ObjectId>> {
        self.workspace_head(&self.workspace)
    }

    pub fn workspace_head(&self, name: &str) -> Result<Option<ObjectId>> {
        let path = self.ref_path(name);
        match fs::read_to_string(&path) {
            Ok(text) => Ok(Some(ObjectId::from_hex(text.trim()).map_err(Fail::from)?)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    pub fn set_workspace_head(&self, name: &str, id: ObjectId) -> Result<()> {
        write_ref(&self.ref_path(name), id)
    }

    pub fn set_head(&self, id: ObjectId) -> Result<()> {
        self.set_workspace_head(&self.workspace, id)
    }

    /// Every workspace name known here: `main`, linked worktree
    /// directories and ref files, unioned (a workspace whose
    /// worktree was deleted by hand still has a ref worth keeping).
    pub fn workspace_names(&self) -> Result<BTreeSet<String>> {
        let mut names: BTreeSet<String> = BTreeSet::from(["main".to_string()]);
        let linked = self.main_root.join(".workspaces");
        if let Ok(rd) = fs::read_dir(&linked) {
            for e in rd.flatten() {
                // file_type comes free with getdents; path().is_dir()
                // would stat every entry.
                if e.file_type().is_ok_and(|f| f.is_dir()) {
                    names.insert(e.file_name().to_string_lossy().into_owned());
                }
            }
        }
        let refs = self.common.join("refs/workspaces");
        if let Ok(rd) = fs::read_dir(&refs) {
            for e in rd.flatten() {
                if e.file_name().to_string_lossy().ends_with(".tmp") {
                    continue;
                }
                names.insert(e.file_name().to_string_lossy().into_owned());
            }
        }
        Ok(names)
    }

    /// Named sync targets from `.speedrun/remotes`
    /// (`name<TAB>path-or-url` per line). A name may point at a
    /// bare speedrun directory on mesh-shared storage, or at a
    /// LosOS Repos URL for `sync push-git`.
    pub fn remotes(&self) -> std::collections::BTreeMap<String, String> {
        let mut out = std::collections::BTreeMap::new();
        if let Ok(text) = fs::read_to_string(self.common.join("remotes")) {
            for line in text.lines() {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }
                if let Some((name, target)) = line.split_once('\t').or_else(|| line.split_once('='))
                {
                    out.insert(name.trim().to_string(), target.trim().to_string());
                }
            }
        }
        out
    }

    pub fn save_remotes(&self, remotes: &std::collections::BTreeMap<String, String>) -> Result<()> {
        let mut text = String::new();
        for (name, target) in remotes {
            text.push_str(&format!("{name}\t{target}\n"));
        }
        let path = self.common.join("remotes");
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, text)?;
        fs::rename(&tmp, &path)?;
        Ok(())
    }

    /// Resolve a sync target argument: `mesh:<name>`, a bare remote
    /// name, or the argument itself as a path/URL.
    pub fn resolve_target(&self, arg: &str) -> String {
        let remotes = self.remotes();
        if let Some(name) = arg.strip_prefix("mesh:") {
            if let Some(t) = remotes.get(name) {
                return t.clone();
            }
        }
        if let Some(t) = remotes.get(arg) {
            return t.clone();
        }
        arg.to_string()
    }

    pub fn worktree_root(&self, name: &str) -> PathBuf {
        if name == "main" {
            self.main_root.clone()
        } else {
            self.main_root.join(".workspaces").join(name)
        }
    }

    pub(crate) fn author(&self) -> String {
        if let Ok(a) = std::env::var("SPEEDRUN_AUTHOR") {
            if !a.is_empty() {
                return a;
            }
        }
        if let Ok(text) = fs::read_to_string(self.common.join("config")) {
            for line in text.lines() {
                if let Some(v) = line.strip_prefix("author=") {
                    return v.trim().to_string();
                }
            }
        }
        match std::env::var("USER") {
            Ok(u) if !u.is_empty() => format!("{u} <{u}@localhost>"),
            _ => "speedrun <speedrun@localhost>".to_string(),
        }
    }
}

/// Write a ref file: `<hex>\n` via a sibling temp + rename. The
/// parent almost always exists (init_common made it), so only a
/// NotFound pays for create_dir_all.
pub fn write_ref(path: &Path, id: ObjectId) -> Result<()> {
    let tmp = path.with_extension("tmp");
    let mut text = id.to_hex();
    text.push('\n');
    match fs::write(&tmp, &text) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&tmp, &text)?;
        }
        Err(e) => return Err(e.into()),
    }
    fs::rename(&tmp, path)?;
    Ok(())
}

pub fn valid_workspace_name(name: &str) -> Result<()> {
    let ok = !name.is_empty()
        && name.len() <= 64
        && name != "main"
        && name != "."
        && name != ".."
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'));
    if ok {
        Ok(())
    } else {
        Err(Fail::new(
            "speedrun::bad-workspace-name",
            format!("invalid workspace name {name:?}"),
        )
        .help("use letters, digits, '-', '_' or '.', 64 chars at most; 'main' is taken"))
    }
}

/// Create the common-dir skeleton at `common` (idempotent).
pub fn init_common(common: &Path) -> Result<()> {
    fs::create_dir_all(common.join("objects"))?;
    fs::create_dir_all(common.join("refs/workspaces"))?;
    fs::create_dir_all(common.join("workspaces/main"))?;
    Ok(())
}

pub fn init_at(path: &Path) -> Result<Repo> {
    let marker = path.join(".speedrun");
    if marker.is_file() {
        return Err(Fail::new(
            "speedrun::linked-workspace",
            format!("{} is a linked workspace", path.display()),
        ));
    }
    if marker.is_dir() {
        info!(path = %path.display(), "repository already initialised");
        out!("already a speedrun repository: {}", path.display());
    } else {
        init_common(&marker)?;
        out!("initialised speedrun repository in {}", path.display());
    }
    Ok(Repo {
        root: path.to_path_buf(),
        main_root: path.to_path_buf(),
        common: marker,
        workspace: "main".to_string(),
        is_main: true,
    })
}

/// `path` as a bare common dir if it already is one, as a repo root,
/// or as a linked workspace; `None` if it is none of those.
pub fn resolve_remote(path: &Path) -> Option<PathBuf> {
    if path.join("objects").is_dir() {
        return Some(path.to_path_buf());
    }
    let dot = path.join(".speedrun");
    if dot.is_dir() {
        return Some(dot);
    }
    if dot.is_file() {
        if let Ok(text) = fs::read_to_string(&dot) {
            for line in text.lines() {
                if let Some(v) = line.strip_prefix("speedrun-dir:") {
                    return Some(PathBuf::from(v.trim()));
                }
            }
        }
    }
    None
}

pub fn now_secs() -> i64 {
    if let Ok(v) = std::env::var("SPEEDRUN_TIME") {
        if let Ok(n) = v.trim().parse::<i64>() {
            return n;
        }
    }
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// `YYYY-MM-DD HH:MM:SS` UTC from epoch seconds (civil-from-days).
pub fn format_time(secs: i64) -> String {
    let days = secs.div_euclid(86_400);
    let tod = secs.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    format!(
        "{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02}",
        tod / 3600,
        (tod % 3600) / 60,
        tod % 60
    )
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

// ── Filesystem object store ────────────────────────────────────────

/// A seeded present-set: an immutable snapshot `base` (shared when
/// several worker stores copy into one destination) plus this
/// instance's own insertions since seeding.
struct PresentSet {
    base: Option<Arc<HashSet<ObjectId>>>,
    own: HashSet<ObjectId>,
}

impl PresentSet {
    fn seeded(set: HashSet<ObjectId>) -> PresentSet {
        PresentSet {
            base: None,
            own: set,
        }
    }

    fn contains(&self, id: &ObjectId) -> bool {
        self.own.contains(id) || self.base.as_ref().is_some_and(|b| b.contains(id))
    }
}

pub struct FsStore {
    pub objects_dir: PathBuf,
    pub common: PathBuf,
    /// Fanout subdirs already created by this process (256 possible).
    dirs_seen: [bool; 256],
    /// Per-instance random tmp token: tmp names must not collide
    /// across processes sharing a store (mesh filesystems, pid reuse).
    tmp_token: u64,
    tmp_seq: u64,
    /// Cached at construction: `process::id()` is a syscall, and
    /// tmp naming runs it once per published object.
    pid: u32,
    /// In-process present-set, authoritative once seeded: `has` and
    /// the put paths consult it instead of statting the object path.
    /// Seeded lazily by a full scan on first use (an empty or not yet
    /// created objects dir seeds an empty set), then updated on
    /// every publish. `None` means never seeded: `copy_raw_to`'s
    /// destination check then falls back to a stat rather than
    /// forcing a scan per worker.
    ///
    /// The trust is process-lifetime only: another process writing
    /// or deleting objects in the same store after seeding is not
    /// seen (misses then rewrite identical bytes, harmless; hits
    /// could skip a needed write if the object was deleted). Reads
    /// (`get`/`get_shallow`) never consult it.
    present: Option<PresentSet>,
}

/// Hex form of an id in a stack buffer (see `path_for`).
fn hex_buf(id: &ObjectId) -> [u8; 64] {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut buf = [0u8; 64];
    for (i, b) in id.0.iter().enumerate() {
        buf[2 * i] = HEX[(b >> 4) as usize];
        buf[2 * i + 1] = HEX[(b & 0xf) as usize];
    }
    buf
}

/// Write all of `parts` with as few syscalls as the parts allow:
/// one part is one `write`, the two-part chunk case (tag + payload)
/// is one `writev`, anything else falls back to per-part writes.
/// A short `writev` advances the slice list and retries, exactly
/// like `write_all` loops on a short `write`.
fn write_parts(f: &mut fs::File, parts: &[&[u8]]) -> std::io::Result<()> {
    use std::io::Write as _;
    match parts {
        [only] => f.write_all(only),
        [a, b] => {
            let mut bufs = [std::io::IoSlice::new(a), std::io::IoSlice::new(b)];
            let mut rest: &mut [std::io::IoSlice] = &mut bufs;
            while !rest.is_empty() {
                let n = f.write_vectored(rest)?;
                if n == 0 {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::WriteZero,
                        "failed to write whole buffer",
                    ));
                }
                std::io::IoSlice::advance_slices(&mut rest, n);
            }
            Ok(())
        }
        _ => {
            for part in parts {
                f.write_all(part)?;
            }
            Ok(())
        }
    }
}

fn tmp_token() -> u64 {
    let mut buf = [0u8; 8];
    if let Ok(mut f) = fs::File::open("/dev/urandom") {
        use std::io::Read as _;
        if f.read_exact(&mut buf).is_ok() {
            return u64::from_le_bytes(buf);
        }
    }
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    nanos ^ ((std::process::id() as u64) << 32) ^ 0x9e37_79b9_7f4a_7c15
}

impl FsStore {
    pub fn new(common: &Path) -> FsStore {
        FsStore {
            objects_dir: common.join("objects"),
            common: common.to_path_buf(),
            dirs_seen: [false; 256],
            tmp_token: tmp_token(),
            tmp_seq: 0,
            pid: std::process::id(),
            present: None,
        }
    }

    /// A store whose objects dir is known empty (a just-initialised
    /// clone destination): seeds the present-set without a scan.
    pub fn new_known_empty(common: &Path) -> FsStore {
        let mut store = FsStore::new(common);
        store.present = Some(PresentSet::seeded(HashSet::new()));
        store
    }

    /// A store seeded from a snapshot the caller already scanned
    /// (sync planning): workers share the `Arc` instead of each
    /// rescanning the destination.
    pub fn with_shared_present(common: &Path, present: Arc<HashSet<ObjectId>>) -> FsStore {
        let mut store = FsStore::new(common);
        store.present = Some(PresentSet {
            base: Some(present),
            own: HashSet::new(),
        });
        store
    }

    /// Seed the present-set by scanning the objects dir, once.
    fn ensure_present(&mut self) {
        if self.present.is_none() {
            let scanned = self.scan_set();
            self.present = Some(PresentSet::seeded(scanned));
        }
    }

    fn contains_present(&self, id: &ObjectId) -> bool {
        self.present.as_ref().is_some_and(|p| p.contains(id))
    }

    fn insert_present(&mut self, id: ObjectId) {
        if let Some(p) = &mut self.present {
            p.own.insert(id);
        }
    }

    /// Record that `id` was deleted from this store by this process
    /// (gc): a shared base cannot be shrunk, so materialise it into
    /// `own` on first removal.
    pub fn note_removed(&mut self, id: ObjectId) {
        if let Some(p) = &mut self.present {
            if p.base.is_some() {
                let base = p.base.take().unwrap();
                p.own.extend(base.iter().copied());
            }
            p.own.remove(&id);
        }
    }

    pub fn path_for(&self, id: &ObjectId) -> PathBuf {
        // Hex into a stack buffer: this runs per object per store
        // operation, and a String + format! per call adds up.
        let buf = hex_buf(id);
        use std::os::unix::ffi::OsStrExt;
        self.objects_dir
            .join(std::ffi::OsStr::from_bytes(&buf[..2]))
            .join(std::ffi::OsStr::from_bytes(&buf[2..]))
    }

    /// The fanout dir for `id`, created once per process instead of
    /// a create_dir_all (with its per-component stats) per object.
    /// One join from the precomputed hex: the publish paths used to
    /// rebuild the full object path here, clone its parent, and
    /// rebuild the path again in `publish` — three allocations and
    /// two path computations per object for one parent and one path.
    fn fanout_dir(&mut self, id: &ObjectId, hex: &[u8; 64]) -> PathBuf {
        use std::os::unix::ffi::OsStrExt;
        let parent = self
            .objects_dir
            .join(std::ffi::OsStr::from_bytes(&hex[..2]));
        if !self.dirs_seen[id.0[0] as usize] {
            let _ = fs::create_dir_all(&parent);
            self.dirs_seen[id.0[0] as usize] = true;
        }
        parent
    }

    fn tmp_path(&mut self, parent: &Path) -> PathBuf {
        self.tmp_seq += 1;
        parent.join(format!(
            ".tmp-{:x}-{}-{}",
            self.tmp_token, self.tmp_seq, self.pid
        ))
    }

    /// Write `parts` to a fresh tmp file in `parent` (create_new, so
    /// a collision retries with the next sequence instead of
    /// truncating someone else's tmp), returning its path.
    fn write_tmp(&mut self, parent: &Path, parts: &[&[u8]]) -> speedrun_core::Result<PathBuf> {
        for _ in 0..8 {
            let tmp = self.tmp_path(parent);
            match fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&tmp)
            {
                Ok(mut f) => {
                    write_parts(&mut f, parts)
                        .map_err(|e| speedrun_core::Error::Io(e.to_string()))?;
                    return Ok(tmp);
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(speedrun_core::Error::Io(e.to_string())),
            }
        }
        Err(speedrun_core::Error::Io("tmp name collision".into()))
    }

    fn publish(
        &mut self,
        path: &Path,
        id: ObjectId,
        tmp: PathBuf,
    ) -> speedrun_core::Result<ObjectId> {
        match fs::rename(&tmp, path) {
            Ok(()) => {
                self.insert_present(id);
                Ok(id)
            }
            Err(e) => {
                let _ = fs::remove_file(&tmp);
                if path.exists() {
                    self.insert_present(id);
                    Ok(id)
                } else {
                    Err(speedrun_core::Error::Io(e.to_string()))
                }
            }
        }
    }

    /// tmp+rename publish of `parts` under `id`. The caller has
    /// already done the presence check (present-set or stat), so
    /// this always writes: on a raced duplicate the rename simply
    /// replaces identical content-addressed bytes atomically.
    fn publish_parts(&mut self, id: &ObjectId, parts: &[&[u8]]) -> speedrun_core::Result<ObjectId> {
        use std::os::unix::ffi::OsStrExt;
        let hex = hex_buf(id);
        let parent = self.fanout_dir(id, &hex);
        let path = parent.join(std::ffi::OsStr::from_bytes(&hex[2..]));
        let tmp = self.write_tmp(&parent, parts)?;
        self.publish(&path, *id, tmp)
    }

    /// Store an object whose id the caller already computed (scan
    /// workers and tree plans know theirs; re-hashing it here was
    /// pure waste). Chunks never materialize an encoded copy.
    pub fn put_known(&mut self, id: ObjectId, object: &Object) -> speedrun_core::Result<ObjectId> {
        self.ensure_present();
        if self.contains_present(&id) {
            return Ok(id);
        }
        match object {
            Object::Chunk(bytes) => self.publish_parts(&id, &[b"C", bytes]),
            _ => {
                let bytes = object.encode();
                self.publish_parts(&id, &[&bytes])
            }
        }
    }

    /// Raw stored bytes (the encoded form `put` wrote), for verify:
    /// the id is defined as the hash of exactly these bytes, so
    /// checking needs no decode+re-encode round trip.
    pub fn raw_bytes(&self, id: &ObjectId) -> Result<Option<Vec<u8>>> {
        match fs::read(self.path_for(id)) {
            Ok(b) => Ok(Some(b)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// Stored size without reading the object.
    pub fn object_len(&self, id: &ObjectId) -> u64 {
        fs::metadata(self.path_for(id))
            .map(|m| m.len())
            .unwrap_or(0)
    }

    /// Copy one object file verbatim to `dst` (sync transfers): no
    /// decode, no encode, one hash to verify while reading. Returns
    /// the byte count. `dst` gains the object only via tmp+rename.
    pub fn copy_raw_to(&mut self, id: &ObjectId, dst: &mut FsStore) -> speedrun_core::Result<u64> {
        let src_path = self.path_for(id);
        let bytes = fs::read(&src_path).map_err(|e| speedrun_core::Error::Io(e.to_string()))?;
        if ObjectId::from_bytes(&bytes) != *id {
            return Err(speedrun_core::Error::Io(format!(
                "object {} failed its hash check in the source store",
                id.to_hex()
            )));
        }
        let len = bytes.len() as u64;
        // Seeded destination: trust the set. Unseeded: stat (never
        // force a scan here; copy workers share a seeded base via
        // with_shared_present instead).
        let known_present = match &dst.present {
            Some(p) => p.contains(id),
            None => dst.path_for(id).exists(),
        };
        if known_present {
            return Ok(len);
        }
        use std::os::unix::ffi::OsStrExt;
        let hex = hex_buf(id);
        let parent = dst.fanout_dir(id, &hex);
        let path = parent.join(std::ffi::OsStr::from_bytes(&hex[2..]));
        let tmp = dst.write_tmp(&parent, &[&bytes])?;
        dst.publish(&path, *id, tmp)?;
        Ok(len)
    }

    /// Store an object received as raw encoded bytes (a sync over
    /// HTTP), refusing bytes that do not hash to `id`. Returns the
    /// byte count.
    pub fn put_raw(&mut self, id: &ObjectId, bytes: &[u8]) -> Result<u64> {
        if ObjectId::from_bytes(bytes) != *id {
            return Err(Fail::new(
                "speedrun::corrupt-transfer",
                format!("object {} failed its hash check on arrival", id.to_hex()),
            ));
        }
        if self.path_for(id).exists() {
            return Ok(bytes.len() as u64);
        }
        use std::os::unix::ffi::OsStrExt;
        let hex = hex_buf(id);
        let parent = self.fanout_dir(id, &hex);
        let path = parent.join(std::ffi::OsStr::from_bytes(&hex[2..]));
        let tmp = self.write_tmp(&parent, &[bytes])?;
        self.publish(&path, *id, tmp)?;
        Ok(bytes.len() as u64)
    }

    pub fn scan_objects(&self) -> Result<BTreeSet<ObjectId>> {
        Ok(self.scan_set().into_iter().collect())
    }

    /// The scan behind `scan_objects`, collecting straight into the
    /// set the present-cache seeds from (no BTree round trip).
    fn scan_set(&self) -> HashSet<ObjectId> {
        use std::os::unix::ffi::OsStrExt;
        let mut out = HashSet::new();
        let Ok(rd) = fs::read_dir(&self.objects_dir) else {
            return out;
        };
        for sub in rd.flatten() {
            let dir_b = sub.file_name().as_os_str().as_bytes().to_vec();
            if dir_b.len() != 2 {
                continue;
            }
            let Ok(rd2) = fs::read_dir(sub.path()) else {
                continue;
            };
            for f in rd2.flatten() {
                if !f.file_type().is_ok_and(|t| t.is_file()) {
                    continue;
                }
                let name_b = f.file_name().as_os_str().as_bytes().to_vec();
                if name_b.len() != 62 {
                    continue;
                }
                if let Ok(id) = ObjectId::from_hex_parts(&dir_b, &name_b) {
                    out.insert(id);
                }
            }
        }
        out
    }
}

impl Store for FsStore {
    fn get(&mut self, id: &ObjectId) -> speedrun_core::Result<Option<Object>> {
        let path = self.path_for(id);
        match fs::read(&path) {
            Ok(bytes) => Ok(Some(Object::decode(&bytes)?)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(speedrun_core::Error::Io(e.to_string())),
        }
    }

    fn get_shallow(
        &mut self,
        id: &ObjectId,
    ) -> speedrun_core::Result<Option<speedrun_core::store::Shallow>> {
        use speedrun_core::store::Shallow;
        use std::io::{Read as _, Seek as _, SeekFrom};
        let path = self.path_for(id);
        let mut f = match fs::File::open(&path) {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(speedrun_core::Error::Io(e.to_string())),
        };
        let mut tag = [0u8; 1];
        match f.read_exact(&mut tag) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
                return Err(speedrun_core::Error::Corrupt("empty object"));
            }
            Err(e) => return Err(speedrun_core::Error::Io(e.to_string())),
        }
        if tag[0] == b'C' {
            // Traversals only need "this is a chunk leaf": never
            // read the payload they are about to discard.
            return Ok(Some(Shallow::Chunk));
        }
        f.seek(SeekFrom::Start(0))
            .map_err(|e| speedrun_core::Error::Io(e.to_string()))?;
        let mut bytes = Vec::new();
        f.read_to_end(&mut bytes)
            .map_err(|e| speedrun_core::Error::Io(e.to_string()))?;
        Ok(Some(Shallow::Full(Object::decode(&bytes)?)))
    }

    fn has(&mut self, id: &ObjectId) -> speedrun_core::Result<bool> {
        self.ensure_present();
        Ok(self.contains_present(id))
    }

    fn put_known(&mut self, id: ObjectId, object: &Object) -> speedrun_core::Result<ObjectId> {
        FsStore::put_known(self, id, object)
    }

    /// Borrowed-parts fast path for the blob-building hot path.
    /// The trait default hashes, probes `has`, then clones the
    /// chunk into an `Object` and probes again in `put_known`;
    /// here the tag+payload go straight to the tmp file under the
    /// one present-set probe (the clone alone was a 4 KiB copy and
    /// an allocation per chunk on the import path).
    fn put_chunk(&mut self, bytes: &[u8]) -> speedrun_core::Result<ObjectId> {
        let id = speedrun_core::chunk::chunk_id(bytes);
        self.ensure_present();
        if self.contains_present(&id) {
            return Ok(id);
        }
        self.publish_parts(&id, &[b"C", bytes])
    }

    fn put(&mut self, object: &Object) -> speedrun_core::Result<ObjectId> {
        // Chunks: hash in place (Object::id), exists-check by id,
        // write tag+payload with no encoded copy. Other kinds are
        // small: encode once, hash the buffer, same publish path.
        if let Object::Chunk(bytes) = object {
            let id = object.id();
            self.ensure_present();
            if self.contains_present(&id) {
                return Ok(id);
            }
            return self.publish_parts(&id, &[b"C", bytes]);
        }
        let bytes = object.encode();
        let id = ObjectId::from_bytes(&bytes);
        self.ensure_present();
        if self.contains_present(&id) {
            return Ok(id);
        }
        self.publish_parts(&id, &[&bytes])
    }
}

// ── Worktree scan with stat cache ──────────────────────────────────

#[derive(Clone, PartialEq, Eq)]
pub(crate) struct StatEntry {
    pub(crate) size: u64,
    pub(crate) mtime_ns: i128,
    pub(crate) mode: u32,
    pub(crate) blob: ObjectId,
}

#[derive(Clone)]
pub(crate) struct WalkEntry {
    rel: String,
    abs: PathBuf,
}

const SKIP_DIRS_ANYWHERE: [&str; 4] = [".git", "node_modules", "__pycache__", ".direnv"];

fn load_ignore_patterns(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    for name in [".speedrunignore", ".gitignore"] {
        if let Ok(text) = fs::read_to_string(root.join(name)) {
            out.extend(
                text.lines()
                    .map(|l| l.trim().to_string())
                    .filter(|l| !l.is_empty() && !l.starts_with('#')),
            );
        }
    }
    out
}

/// One directory level: files found here, and subdirectories to
/// descend (in encounter order). Shared by the sequential recursion
/// and the parallel frontier walk so ignore semantics cannot drift.
type LevelScan = (Vec<WalkEntry>, Vec<(String, PathBuf)>, Vec<String>);

struct WalkCtx<'a> {
    patterns: &'a [String],
    track_gitlinks: bool,
    tracked_files: &'a BTreeSet<String>,
    tracked_dirs: &'a BTreeSet<String>,
}

fn collect_level(dir: &Path, prefix: &str, ctx: &WalkCtx) -> Result<LevelScan> {
    let patterns = ctx.patterns;
    let track_gitlinks = ctx.track_gitlinks;
    let tracked_files = ctx.tracked_files;
    let tracked_dirs = ctx.tracked_dirs;
    let mut files = Vec::new();
    let mut subdirs: Vec<(String, PathBuf)> = Vec::new();
    let mut gitlink_dirs: Vec<String> = Vec::new();
    for entry in fs::read_dir(dir)?.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let rel = if prefix.is_empty() {
            name.clone()
        } else {
            format!("{prefix}/{name}")
        };
        if prefix.is_empty() && (name == ".speedrun" || name == ".workspaces") {
            continue;
        }
        if prefix.is_empty() && name == "result" {
            // The nix build result symlink at a repo root: a build
            // artefact, never source. A regular file or dir named
            // result is kept. file_type comes from getdents, free.
            if entry.file_type().is_ok_and(|f| f.is_symlink()) {
                continue;
            }
        }
        // Ignore patterns apply to untracked paths only (git
        // semantics): a file the head tree already tracks stays
        // tracked even when a pattern matches it, and a directory
        // holding tracked files is never pruned.
        if patterns.iter().any(|p| matches_ignore(p, &rel))
            && !tracked_files.contains(&rel)
            && !tracked_dirs.contains(&rel)
        {
            continue;
        }
        let ft = entry.file_type()?;
        if ft.is_dir() {
            if SKIP_DIRS_ANYWHERE.contains(&name.as_str()) && !tracked_dirs.contains(&rel) {
                continue;
            }
            if track_gitlinks && entry.path().join(".git").exists() {
                // A nested repository (a submodule checkout): its
                // files are not ours to flatten into this tree.
                // Record the path; ensure_snapshot reattaches the
                // head tree's gitlink entry for it.
                gitlink_dirs.push(rel);
                continue;
            }
            subdirs.push((rel, entry.path()));
        } else if ft.is_file() || ft.is_symlink() {
            files.push(WalkEntry {
                rel,
                abs: entry.path(),
            });
        }
    }
    Ok((files, subdirs, gitlink_dirs))
}

fn collect_rec(
    dir: &Path,
    prefix: &str,
    ctx: &WalkCtx,
    out: &mut Vec<WalkEntry>,
    gitlink_dirs: &mut Vec<String>,
) -> Result<()> {
    let (files, subdirs, links) = collect_level(dir, prefix, ctx)?;
    out.extend(files);
    gitlink_dirs.extend(links);
    for (rel, abs) in subdirs {
        collect_rec(&abs, &rel, ctx, out, gitlink_dirs)?;
    }
    Ok(())
}

fn collect_walk(
    root: &Path,
    patterns: &[String],
    workers: usize,
    tracked_files: &BTreeSet<String>,
    tracked_dirs: &BTreeSet<String>,
) -> Result<(Vec<WalkEntry>, Vec<String>)> {
    // Gitlink tracking only where submodules are declared: the
    // .git-probe per directory and the head-tree reattach in
    // ensure_snapshot cost nothing on the 99% path.
    let track = root.join(".gitmodules").exists();
    let ctx = WalkCtx {
        patterns,
        track_gitlinks: track,
        tracked_files,
        tracked_dirs,
    };
    if workers <= 1 {
        let mut out = Vec::new();
        let mut links = Vec::new();
        collect_rec(root, "", &ctx, &mut out, &mut links)?;
        out.sort_by(|a, b| a.rel.cmp(&b.rel));
        return Ok((out, links));
    }
    // Frontier expansion in this thread until there are at least
    // `workers` whole-subtree tasks, then scoped workers walk each
    // subtree with the same collect_rec. Coarse tasks (subtrees,
    // not directories) keep synchronisation off the hot path;
    // measured ~2.6x on the walk phase at 16 workers.
    let (mut files, subs, mut links) = collect_level(root, "", &ctx)?;
    let mut queue: std::collections::VecDeque<(String, PathBuf)> = subs.into_iter().collect();
    let mut tasks: Vec<(String, PathBuf)> = Vec::new();
    while let Some(task) = queue.pop_front() {
        if tasks.len() + queue.len() + 1 >= workers {
            tasks.push(task);
            tasks.extend(queue);
            break;
        }
        let (f, ss, ls) = collect_level(&task.1, &task.0, &ctx)?;
        files.extend(f);
        links.extend(ls);
        queue.extend(ss);
    }
    if tasks.is_empty() {
        files.sort_by(|a, b| a.rel.cmp(&b.rel));
        return Ok((files, links));
    }
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::Mutex;
    let next = AtomicUsize::new(0);
    let failed = AtomicBool::new(false);
    let err: Mutex<Option<String>> = Mutex::new(None);
    let merged: Mutex<Vec<WalkEntry>> = Mutex::new(files);
    let merged_links: Mutex<Vec<String>> = Mutex::new(links);
    std::thread::scope(|s| {
        for _ in 0..workers.min(tasks.len()) {
            s.spawn(|| {
                let mut local: Vec<WalkEntry> = Vec::new();
                let mut local_links: Vec<String> = Vec::new();
                loop {
                    if failed.load(Ordering::SeqCst) {
                        break;
                    }
                    let i = next.fetch_add(1, Ordering::SeqCst);
                    if i >= tasks.len() {
                        break;
                    }
                    let (rel, abs) = &tasks[i];
                    local.clear();
                    local_links.clear();
                    match collect_rec(abs, rel, &ctx, &mut local, &mut local_links) {
                        Ok(()) => {
                            if let Ok(mut m) = merged.lock() {
                                m.append(&mut local);
                            }
                            if let Ok(mut m) = merged_links.lock() {
                                m.append(&mut local_links);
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
        return Err(Fail::new("speedrun::scan", msg));
    }
    let mut out = merged.into_inner().unwrap_or_else(|e| e.into_inner());
    out.sort_by(|a, b| a.rel.cmp(&b.rel));
    let links = merged_links.into_inner().unwrap_or_else(|e| e.into_inner());
    Ok((out, links))
}

pub(crate) fn stat_of(md: &fs::Metadata, is_link: bool) -> Result<(u64, i128, u32)> {
    let mtime_ns: i128 = match md.modified() {
        Ok(t) => match t.duration_since(UNIX_EPOCH) {
            Ok(d) => d.as_nanos() as i128,
            Err(e) => -(e.duration().as_nanos() as i128),
        },
        Err(_) => 0,
    };
    if is_link {
        // lstat st_size of a symlink is its target's byte length:
        // no read_link syscall needed just to measure it.
        return Ok((md.len(), mtime_ns, MODE_SYMLINK));
    }
    #[allow(unused_imports)]
    use std::os::unix::fs::MetadataExt;
    let mode = if md.mode() & 0o111 != 0 {
        MODE_EXEC
    } else {
        MODE_FILE
    };
    Ok((md.len(), mtime_ns, mode))
}

fn load_stat_cache(path: &Path) -> BTreeMap<String, StatEntry> {
    let mut out = BTreeMap::new();
    let Ok(text) = fs::read_to_string(path) else {
        return out;
    };
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() != 5 {
            continue;
        }
        let (Ok(size), Ok(mtime), Ok(mode), Ok(blob)) = (
            f[1].parse::<u64>(),
            f[2].parse::<i128>(),
            u32::from_str_radix(f[3], 8),
            ObjectId::from_hex(f[4]),
        ) else {
            continue;
        };
        out.insert(
            f[0].to_string(),
            StatEntry {
                size,
                mtime_ns: mtime,
                mode,
                blob,
            },
        );
    }
    out
}

fn save_stat_cache(path: &Path, entries: &BTreeMap<String, StatEntry>) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut text = String::new();
    for (p, e) in entries {
        if p.contains('\t') || p.contains('\n') {
            continue;
        }
        text.push_str(&format!(
            "{p}\t{}\t{}\t{:o}\t{}\n",
            e.size,
            e.mtime_ns,
            e.mode,
            e.blob.to_hex()
        ));
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, text)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

struct Processed {
    rel: String,
    mode: u32,
    blob: ObjectId,
    stat: StatEntry,
    objects: Vec<(ObjectId, Object)>,
}

/// A file the stat cache could not vouch for, carrying the stat
/// the scan already took so the hashing worker does not stat the
/// same file twice more (once for the link check, once in stat_of).
struct Pending {
    entry: WalkEntry,
    pre: Option<(u64, i128, u32, bool)>,
}

fn process_entry(pending: &Pending) -> std::result::Result<Processed, String> {
    let entry = &pending.entry;
    let (is_link, pre_stat) = match pending.pre {
        Some((_, _, _, link)) => (link, pending.pre),
        None => {
            let md = fs::symlink_metadata(&entry.abs).map_err(|e| format!("{}: {e}", entry.rel))?;
            let link = md.file_type().is_symlink();
            (
                link,
                stat_of(&md, link).ok().map(|(s, m, mo)| (s, m, mo, link)),
            )
        }
    };
    let data: Vec<u8> = if is_link {
        fs::read_link(&entry.abs)
            .map_err(|e| format!("{}: {e}", entry.rel))?
            .as_os_str()
            .as_bytes()
            .to_vec()
    } else {
        fs::read(&entry.abs).map_err(|e| format!("{}: {e}", entry.rel))?
    };
    let (size, mtime_ns, mode) = match pre_stat {
        Some((size, mtime_ns, mode, _)) => (size, mtime_ns, mode),
        None => {
            let md = fs::symlink_metadata(&entry.abs).map_err(|e| e.to_string())?;
            stat_of(&md, is_link).map_err(|e| e.to_string())?
        }
    };
    let chunks = chunk_data(&data);
    let mut objects: Vec<(ObjectId, Object)> = Vec::with_capacity(chunks.len() + 1);
    let mut ids = Vec::with_capacity(chunks.len());
    for (id, bytes) in chunks {
        objects.push((id, Object::Chunk(bytes)));
        ids.push(id);
    }
    let blob_obj = Object::Blob(ids);
    let blob = blob_obj.id();
    objects.push((blob, blob_obj));
    Ok(Processed {
        rel: entry.rel.clone(),
        mode,
        blob,
        stat: StatEntry {
            size,
            mtime_ns,
            mode,
            blob,
        },
        objects,
    })
}

pub fn scan_worktree(
    repo: &Repo,
    store: &mut FsStore,
    jobs: usize,
    tracked: Option<&FileMap>,
) -> Result<(FileMap, BTreeMap<String, StatEntry>, Vec<String>)> {
    let patterns = load_ignore_patterns(&repo.root);
    let tracked_files: BTreeSet<String> = tracked
        .map(|m| m.keys().cloned().collect())
        .unwrap_or_default();
    let mut tracked_dirs: BTreeSet<String> = BTreeSet::new();
    for path in &tracked_files {
        let mut anc = Path::new(path).parent().map(|p| p.to_path_buf());
        while let Some(d) = anc {
            if d.as_os_str().is_empty() {
                break;
            }
            anc = d.parent().map(|p| p.to_path_buf());
            tracked_dirs.insert(d.to_string_lossy().into_owned());
        }
    }
    let (walk, gitlink_dirs) =
        collect_walk(&repo.root, &patterns, jobs, &tracked_files, &tracked_dirs)?;
    let cache_path = repo.meta_dir(&repo.workspace).join("stat-cache");
    let cache = load_stat_cache(&cache_path);

    let mut files: FileMap = FileMap::new();
    let mut stats: BTreeMap<String, StatEntry> = BTreeMap::new();
    let mut pending: Vec<Pending> = Vec::new();

    for entry in walk {
        // One lstat per file: the metadata gives both the link
        // check and the stat parts.
        let Ok(md) = fs::symlink_metadata(&entry.abs) else {
            pending.push(Pending { entry, pre: None });
            continue;
        };
        let is_link = md.file_type().is_symlink();
        let Ok((size, mtime_ns, mode)) = stat_of(&md, is_link) else {
            pending.push(Pending { entry, pre: None });
            continue;
        };
        let hit = cache
            .get(&entry.rel)
            .filter(|c| c.size == size && c.mtime_ns == mtime_ns && c.mode == mode);
        // A stat-cache hit is trusted without a store probe: the
        // snapshot path verifies blob presence before committing
        // (see ensure_snapshot), and probing every file on every
        // status was a stat per file on top of the walk's own.
        match hit {
            Some(c) => {
                files.insert(entry.rel.clone(), (mode, c.blob));
                stats.insert(entry.rel, c.clone());
            }
            _ => {
                pending.push(Pending {
                    entry: entry.clone(),
                    pre: Some((size, mtime_ns, mode, is_link)),
                });
            }
        }
    }

    // Hash pending files in parallel waves (bounded memory: a wave's
    // chunk bytes are dropped once written), one writer thread here.
    // Worker count is the caller's; the hashing is CPU work and
    // shares nothing between files.
    let workers = jobs.max(1);
    for wave in pending.chunks(128) {
        let results: std::result::Result<Vec<Processed>, String> = std::thread::scope(|s| {
            let mut handles = Vec::new();
            let chunk_size = wave.len().div_ceil(workers).max(1);
            for slice in wave.chunks(chunk_size) {
                handles.push(s.spawn(move || slice.iter().map(process_entry).collect::<Vec<_>>()));
            }
            let mut all = Vec::new();
            for h in handles {
                match h.join() {
                    Ok(v) => {
                        for item in v {
                            match item {
                                Ok(p) => all.push(p),
                                Err(e) => return Err(e),
                            }
                        }
                    }
                    Err(_) => return Err("worker thread panicked".to_string()),
                }
            }
            Ok(all)
        });
        let groups = results.map_err(|e| Fail::new("speedrun::scan", e))?;
        for p in groups {
            for (oid, obj) in &p.objects {
                store.put_known(*oid, obj)?;
            }
            files.insert(p.rel.clone(), (p.mode, p.blob));
            stats.insert(p.rel, p.stat);
        }
    }

    if stats != cache {
        save_stat_cache(&cache_path, &stats)?;
    }
    Ok((files, stats, gitlink_dirs))
}

// ── Snapshots (auto-commit) ────────────────────────────────────────

pub struct Snapshot {
    pub head: Option<ObjectId>,
    pub created: bool,
    pub tree: ObjectId,
    pub files: FileMap,
    /// First-parent tree of this snapshot's head (None for a root
    /// snapshot or no head). Changes vs the parent are computed
    /// lazily by snapshot_changes: most commands never need them,
    /// and computing them unconditionally made every command walk
    /// the diff.
    pub parent_tree: Option<ObjectId>,
    /// Per-file stat at snapshot time, for callers that verify
    /// inputs afterwards without re-reading unchanged files.
    pub stats: std::collections::BTreeMap<String, StatEntry>,
}

pub fn tree_of_commit<S: Store>(store: &mut S, id: ObjectId) -> Result<ObjectId> {
    match store.get(&id)? {
        Some(Object::Commit(c)) => Ok(c.tree),
        Some(other) => Err(Fail::new(
            "speedrun::store",
            format!("expected a commit, got {}", other.kind()),
        )),
        None => Err(Fail::from(speedrun_core::Error::Missing(id))),
    }
}

pub fn commit_of(store: &mut FsStore, id: ObjectId) -> Result<Commit> {
    match store.get(&id)? {
        Some(Object::Commit(c)) => Ok(c),
        Some(other) => Err(Fail::new(
            "speedrun::store",
            format!("expected a commit, got {}", other.kind()),
        )),
        None => Err(Fail::from(speedrun_core::Error::Missing(id))),
    }
}

/// Snapshot the current workspace if its tree moved. This is the
/// auto-commit: called at the top of every command that reads
/// history, so an edit is committed by the next speedrun run in
/// that workspace — never by a daemon, never mid-edit.
pub fn ensure_snapshot(repo: &Repo, store: &mut FsStore, jobs: usize) -> Result<Snapshot> {
    let head = repo.head_id()?;
    // The head tree's file set, loaded once when either ignore
    // patterns or submodules are in play: tracked files are exempt
    // from ignore patterns (a force-added file must not vanish
    // from the next snapshot), and gitlink entries are reattached
    // from it below. With no patterns and no .gitmodules the scan
    // needs neither, and status stays a pure stat walk.
    let has_patterns = !load_ignore_patterns(&repo.root).is_empty();
    let has_gitmodules = repo.root.join(".gitmodules").exists();
    let head_files: Option<FileMap> = match head {
        Some(h) if has_patterns || has_gitmodules => {
            let head_commit = commit_of(store, h)?;
            Some(flatten_root(store, &head_commit.tree)?)
        }
        _ => None,
    };
    let (mut files, stats, gitlink_dirs) = scan_worktree(repo, store, jobs, head_files.as_ref())?;
    // Preserve gitlink entries from the head tree: a submodule
    // checks out as an empty dir or a nested repo, neither of
    // which the scan represents as files — without this the next
    // snapshot would silently delete the submodule (and export
    // would lose it). Only when .gitmodules declares submodules.
    if head.is_some() && has_gitmodules {
        if let Some(h) = head {
            let head_files = match &head_files {
                Some(m) => m.clone(),
                None => {
                    let head_commit = commit_of(store, h)?;
                    flatten_root(store, &head_commit.tree)?
                }
            };
            for (path, entry) in &head_files {
                if entry.0 != speedrun_core::object::MODE_GITLINK {
                    continue;
                }
                let dest = repo.root.join(path);
                let scanned_under = files
                    .keys()
                    .any(|k| k == path || k.starts_with(&format!("{path}/")));
                if (gitlink_dirs.iter().any(|d| d == path) || (dest.is_dir() && !scanned_under))
                    && !files.contains_key(path)
                {
                    files.insert(path.clone(), *entry);
                }
            }
        }
    }
    let (tree, tree_objects) = tree_objects(&files)?;
    let (head_tree, parent_tree) = match head {
        Some(h) => {
            let c = commit_of(store, h)?;
            let parent = match c.parents.first() {
                Some(p) => Some(tree_of_commit(store, *p)?),
                None => None,
            };
            (Some(c.tree), parent)
        }
        None => (None, None),
    };

    if head.is_none() && files.is_empty() {
        // A fresh repository's empty worktree is not a snapshot;
        // committing it would orphan an empty root commit that no
        // command asked for.
        return Ok(Snapshot {
            head: None,
            created: false,
            tree,
            files,
            parent_tree: None,
            stats,
        });
    }

    // A stopped merge: wait while any marker is left, then record it
    // with both parents, even when the resolution equals our tree.
    let pending = match head {
        Some(_) => pending_merge(repo, &repo.workspace)?,
        None => None,
    };
    if let Some(p) = &pending {
        let unresolved = unresolved_paths(repo, p);
        if !unresolved.is_empty() {
            warn!(
                files = %unresolved.join(", "),
                "merge from {} waits: conflict markers left", p.label
            );
            return Ok(Snapshot {
                head,
                created: false,
                tree: head_tree.unwrap_or(tree),
                files,
                parent_tree,
                stats,
            });
        }
    }

    if head_tree == Some(tree) && pending.is_none() {
        return Ok(Snapshot {
            head,
            created: false,
            tree,
            files,
            parent_tree,
            stats,
        });
    }

    // Creating a snapshot: the blobs the stat cache vouched for
    // must actually be in the store (a gc or a hand-deleted object
    // could have taken one), and the tree objects computed purely
    // above now go in.
    for (_, blob) in files.values() {
        if !store.has(blob)? {
            return Err(Fail::new(
                "speedrun::missing-blob",
                format!("blob {} referenced by the stat cache is not in the store", blob.to_hex()),
            )
            .help("delete .speedrun/workspaces/*/stat-cache and run status again to re-hash, or restore the object with `speedrun sync pull`"));
        }
    }
    for (id, obj) in &tree_objects {
        store.put_known(*id, obj)?;
    }

    let mut parents: Vec<ObjectId> = head.into_iter().collect();
    if let Some(p) = &pending {
        parents.push(p.other);
    }
    let message = if let Some(p) = &pending {
        format!("speedrun: merge {}", p.label)
    } else if parents.is_empty() {
        format!(
            "speedrun: initial snapshot of workspace '{}'",
            repo.workspace
        )
    } else {
        format!(
            "speedrun: auto-snapshot of workspace '{}' at {}",
            repo.workspace,
            format_time(now_secs())
        )
    };
    let commit = Commit {
        tree,
        parents,
        message,
        author: repo.author(),
        time: now_secs(),
        git: None,
    };
    let id = store.put(&Object::Commit(commit))?;
    repo.set_head(id)?;
    if pending.is_some() {
        clear_pending_merge(repo)?;
    }
    info!(workspace = %repo.workspace, snapshot = %id.short(), "auto-snapshot");
    Ok(Snapshot {
        head: Some(id),
        created: true,
        tree,
        files,
        parent_tree: head_tree,
        stats,
    })
}

/// The changes of this snapshot vs its first parent, computed on
/// demand (status/diff/check only).
pub fn snapshot_changes(store: &mut FsStore, snap: &Snapshot) -> Result<Vec<PathChange>> {
    if snap.head.is_none() {
        return Ok(Vec::new());
    }
    Ok(changed_paths(store, snap.parent_tree, Some(snap.tree))?)
}

// ── Checkout ───────────────────────────────────────────────────────

pub fn checkout_tree(
    repo: &Repo,
    store: &mut FsStore,
    tree: ObjectId,
    previous: Option<&FileMap>,
    jobs: usize,
) -> Result<()> {
    checkout_tree_ex(repo, store, tree, previous, true, jobs, None)
}

/// Write one file of a checkout (removal of whatever sits there,
/// then stream the blob's chunks straight to disk).
fn write_checkout_file(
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

    let cache_path = repo.meta_dir(&repo.workspace).join("stat-cache");
    let old_cache = if seed {
        load_stat_cache(&cache_path)
    } else {
        BTreeMap::new()
    };
    let mut new_cache: BTreeMap<String, StatEntry> = BTreeMap::new();
    let perm_of =
        |mode: u32| fs::Permissions::from_mode(if mode == MODE_EXEC { 0o755 } else { 0o644 });

    // Phase 1 (serial): decide skips with one lstat per file.
    let mut todo: Vec<(String, u32, ObjectId)> = Vec::new();
    for (path, (mode, blob)) in &target {
        let dest = repo.root.join(path);
        let md_opt = fs::symlink_metadata(&dest).ok();
        let mut skip = false;
        if seed {
            if let (Some(c), Some(md)) = (old_cache.get(path), &md_opt) {
                let disk_link = md.file_type().is_symlink();
                if c.blob == *blob {
                    if let Ok((size, mtime_ns, dmode)) = stat_of(md, disk_link) {
                        if size == c.size && mtime_ns == c.mtime_ns {
                            if dmode == *mode {
                                new_cache.insert(path.clone(), c.clone());
                                skip = true;
                            } else if !disk_link
                                && *mode != MODE_SYMLINK
                                && *mode != speedrun_core::object::MODE_GITLINK
                            {
                                fs::set_permissions(&dest, perm_of(*mode))?;
                                new_cache.insert(
                                    path.clone(),
                                    StatEntry {
                                        mode: *mode,
                                        ..c.clone()
                                    },
                                );
                                skip = true;
                            }
                        }
                    }
                }
            }
        }
        if !skip {
            todo.push((path.clone(), *mode, *blob));
        }
    }

    // Parent directories once, serially, before any worker writes.
    {
        let mut parents: BTreeSet<PathBuf> = BTreeSet::new();
        for (path, _, _) in &todo {
            if let Some(parent) = Path::new(path).parent() {
                if !parent.as_os_str().is_empty() {
                    parents.insert(parent.to_path_buf());
                }
            }
        }
        for parent in parents {
            fs::create_dir_all(repo.root.join(parent))?;
        }
    }

    // Phase 2: write the todo files, fanned out when worthwhile.
    let seed_one = |repo: &Repo,
                    path: &str,
                    mode: u32,
                    blob: ObjectId,
                    cache: &mut BTreeMap<String, StatEntry>| {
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
    };
    if jobs <= 1 || todo.len() < 32 {
        for (path, mode, blob) in &todo {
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

    if seed {
        if new_cache != old_cache {
            save_stat_cache(&cache_path, &new_cache)?;
        }
    } else {
        let _ = fs::remove_file(&cache_path);
    }
    Ok(())
}

// ── Merge a snapshot head into the current workspace ──────────────

/// A merge that stopped on conflicts: the other side's snapshot,
/// how to name it, and the files left with conflict markers. Kept in
/// the workspace's meta dir as `merging` until the next snapshot
/// records the merge or `merge --abort` drops it.
pub struct PendingMerge {
    pub other: ObjectId,
    pub label: String,
    pub paths: Vec<String>,
}

fn pending_path(repo: &Repo, workspace: &str) -> PathBuf {
    repo.meta_dir(workspace).join("merging")
}

/// The workspace's stopped merge, if any. Format: the other
/// snapshot's hex id, the label, then one marked path per line.
pub fn pending_merge(repo: &Repo, workspace: &str) -> Result<Option<PendingMerge>> {
    let text = match fs::read_to_string(pending_path(repo, workspace)) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    let mut lines = text.lines();
    let other = ObjectId::from_hex(lines.next().unwrap_or("").trim()).map_err(Fail::from)?;
    let label = lines.next().unwrap_or("").to_string();
    let paths = lines
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect();
    Ok(Some(PendingMerge {
        other,
        label,
        paths,
    }))
}

fn save_pending_merge(repo: &Repo, pending: &PendingMerge) -> Result<()> {
    let mut text = format!("{}\n{}\n", pending.other.to_hex(), pending.label);
    for path in &pending.paths {
        text.push_str(path);
        text.push('\n');
    }
    let path = pending_path(repo, &repo.workspace);
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, text)?;
    fs::rename(&tmp, &path)?;
    Ok(())
}

pub fn clear_pending_merge(repo: &Repo) -> Result<()> {
    match fs::remove_file(pending_path(repo, &repo.workspace)) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.into()),
    }
}

/// The pending merge's files that still hold a conflict marker.
pub fn unresolved_paths(repo: &Repo, pending: &PendingMerge) -> Vec<String> {
    pending
        .paths
        .iter()
        .filter(|path| {
            fs::read(repo.root.join(path.as_str())).is_ok_and(|bytes| has_conflict_markers(&bytes))
        })
        .cloned()
        .collect()
}

pub enum MergeKind {
    AlreadyUpToDate,
    FastForward,
    Merged(ObjectId),
}

pub fn merge_into(
    repo: &Repo,
    store: &mut FsStore,
    snap: &Snapshot,
    other: ObjectId,
    label: &str,
    jobs: usize,
) -> Result<MergeKind> {
    if let Some(pending) = pending_merge(repo, &repo.workspace)? {
        return Err(Fail::new(
            "speedrun::merge-pending",
            format!("the merge from {} is not finished", pending.label),
        )
        .help(format!(
            "remove the conflict markers from {}, or run `speedrun merge --abort`",
            pending.paths.join(", ")
        )));
    }
    let Some(current) = snap.head else {
        // No local history yet: adopt the other head wholesale.
        let tree = tree_of_commit(store, other)?;
        repo.set_head(other)?;
        checkout_tree(repo, store, tree, Some(&snap.files), jobs)?;
        return Ok(MergeKind::FastForward);
    };
    if current == other {
        return Ok(MergeKind::AlreadyUpToDate);
    }
    // One merge_base decides all three cases: the first ancestor of
    // `current` met walking back from `other` is `other` itself iff
    // other is already contained, and `current` itself iff other
    // fast-forwards from it. (Two is_ancestor walks plus this used
    // to re-traverse the whole history three times.)
    let base = merge_base(store, current, other)?;
    if base == Some(other) {
        return Ok(MergeKind::AlreadyUpToDate);
    }
    if base == Some(current) {
        let tree = tree_of_commit(store, other)?;
        repo.set_head(other)?;
        checkout_tree(repo, store, tree, Some(&snap.files), jobs)?;
        info!(%label, snapshot = %other.short(), "fast-forward");
        return Ok(MergeKind::FastForward);
    }
    let base_tree = match base {
        Some(b) => Some(tree_of_commit(store, b)?),
        None => None,
    };
    let other_tree = tree_of_commit(store, other)?;
    let outcome = merge_trees(store, base_tree, snap.tree, other_tree)?;
    if !outcome.conflicts.is_empty() {
        // Leave the worktree as the merge result: everything that
        // merged, our side of every conflict, and conflict markers in
        // each text file both sides changed. The next snapshot after
        // the markers are gone records the merge with both parents.
        checkout_tree(repo, store, outcome.tree, Some(&snap.files), jobs)?;
        let base_files = match base_tree {
            Some(t) => flatten_root(store, &t)?,
            None => FileMap::new(),
        };
        let ours_files = flatten_root(store, &snap.tree)?;
        let theirs_files = flatten_root(store, &other_tree)?;
        let regular = |m: u32| m == MODE_FILE || m == MODE_EXEC;
        let mut marked: Vec<String> = Vec::new();
        for conflict in &outcome.conflicts {
            let path = &conflict.path;
            let (Some(b), Some(o), Some(t)) = (
                base_files.get(path),
                ours_files.get(path),
                theirs_files.get(path),
            ) else {
                continue;
            };
            if !(regular(b.0) && regular(o.0) && regular(t.0)) {
                continue;
            }
            let (bb, ob, tb) = (
                blob_bytes(store, &b.1)?,
                blob_bytes(store, &o.1)?,
                blob_bytes(store, &t.1)?,
            );
            let ours_label = format!("workspace '{}'", repo.workspace);
            if let Some(text) = merge_text_with_markers(&bb, &ob, &tb, &ours_label, label) {
                fs::write(repo.root.join(path), text)?;
                marked.push(path.clone());
            }
        }
        save_pending_merge(
            repo,
            &PendingMerge {
                other,
                label: label.to_string(),
                paths: marked.clone(),
            },
        )?;
        let detail = outcome
            .conflicts
            .iter()
            .map(|c| format!("  {}", c.reason))
            .collect::<Vec<_>>()
            .join("\n");
        let next = if marked.is_empty() {
            "our side is kept in each; edit as needed, then run any speedrun command to record the merge"
                .to_string()
        } else {
            format!(
                "conflict markers are written into {}; edit them away, then run any speedrun command to record the merge (or `speedrun merge --abort`)",
                marked.join(", ")
            )
        };
        return Err(Fail::new(
            "speedrun::merge-conflict",
            format!(
                "merge from {label} has {} conflict(s)",
                outcome.conflicts.len()
            ),
        )
        .help(format!(
            "the same content changed incompatibly on both sides:\n{detail}\n{next}"
        )));
    }
    let commit = Commit {
        tree: outcome.tree,
        parents: alloc_v(current, other),
        message: format!("speedrun: merge {label}"),
        author: repo.author(),
        time: now_secs(),
        git: None,
    };
    let id = store.put(&Object::Commit(commit))?;
    repo.set_head(id)?;
    checkout_tree(repo, store, outcome.tree, Some(&snap.files), jobs)?;
    info!(%label, snapshot = %id.short(), "merged");
    Ok(MergeKind::Merged(id))
}

fn alloc_v(a: ObjectId, b: ObjectId) -> Vec<ObjectId> {
    vec![a, b]
}

pub fn change_word(kind: &ChangeKind) -> &'static str {
    match kind {
        ChangeKind::Added => "added",
        ChangeKind::Deleted => "deleted",
        ChangeKind::Modified => "modified",
    }
}
