//! A lossless git mirror of a bare speedrun store.
//!
//! `import-git`/`export-git` go through git's fast-export stream,
//! which is enough for a working copy but not for a server: the
//! stream drops committer lines, time zones and signatures, so every
//! commit comes back with a new SHA-1. This module is the server's
//! bridge instead. It reads git objects as they are (`git cat-file
//! --batch`) and keeps the bytes speedrun cannot derive (a commit's
//! headers and message, an annotated tag) inside the speedrun
//! objects, so exporting gives back byte-identical git objects:
//! the same SHA-1 for every blob, tree, commit and tag.
//!
//! Layout inside the store (`<store>/`):
//!
//! ```text
//! objects/            speedrun's objects, as in any store
//! refs/workspaces/    one workspace per git branch (HEAD's is main)
//! refs/git/<ref>      every git ref, full name, as a speedrun id
//! git-head            HEAD: "ref: refs/heads/main" or a speedrun id
//! git-map             branch <TAB> workspace
//! git/s2g/ab/cd…      speedrun id -> git SHA-1
//! git/g2s/ab/cd…      git SHA-1 -> speedrun id
//! git/lock            held while importing or exporting
//! ```
//!
//! `refs/git` is the store's truth. `import` makes it match a git
//! repository; `export` folds workspaces that moved (a speedrun push)
//! into it and then makes the git repository match it.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::io::{BufRead, BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use speedrun_core::hash::ObjectId;
use speedrun_core::object::{Commit, Object, Tag, TreeEntry, MODE_GITLINK};
use speedrun_core::store::{blob_bytes, blob_from_data, get_or_err, Store};

use crate::error::{Fail, Result};
use crate::repo::{init_common, write_ref, FsStore};

const CODE: &str = "speedrun::mirror";

/// Git object kinds, with their pack type numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Commit = 1,
    Tree = 2,
    Blob = 3,
    Tag = 4,
}

impl Kind {
    fn parse(text: &str) -> Option<Kind> {
        Some(match text {
            "commit" => Kind::Commit,
            "tree" => Kind::Tree,
            "blob" => Kind::Blob,
            "tag" => Kind::Tag,
            _ => return None,
        })
    }

    fn name(self) -> &'static str {
        match self {
            Kind::Commit => "commit",
            Kind::Tree => "tree",
            Kind::Blob => "blob",
            Kind::Tag => "tag",
        }
    }
}

/// What a run did, for the caller's log line.
#[derive(Debug, Default)]
pub struct Report {
    pub refs: usize,
    pub objects: usize,
    pub refs_changed: usize,
}

// ---------------------------------------------------------------- git

/// Commands run against a repository the mirror did not start: the
/// environment of a git hook (GIT_DIR, a push's quarantine
/// directory) must not leak into them.
fn git(git_dir: &Path) -> Command {
    let mut cmd = Command::new("git");
    for var in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_INDEX_FILE",
        "GIT_OBJECT_DIRECTORY",
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        "GIT_QUARANTINE_PATH",
        "GIT_NAMESPACE",
        "GIT_COMMON_DIR",
        "GIT_CONFIG_COUNT",
        "GIT_CONFIG_PARAMETERS",
    ] {
        cmd.env_remove(var);
    }
    // The mirror moves refs itself; hooks in the repository (one
    // that calls back into the mirror among them) must not run.
    cmd.arg("-c").arg("core.hooksPath=/dev/null");
    cmd.arg("--git-dir").arg(git_dir);
    cmd
}

fn git_missing(e: std::io::Error) -> Fail {
    Fail::new(CODE, format!("could not run git: {e}")).help("git must be on PATH")
}

fn git_text(git_dir: &Path, args: &[&str]) -> Result<Option<String>> {
    let out = git(git_dir).args(args).output().map_err(git_missing)?;
    if !out.status.success() {
        return Ok(None);
    }
    Ok(Some(String::from_utf8_lossy(&out.stdout).into_owned()))
}

/// One `git cat-file --batch` (or `--batch-check`) process, kept for
/// the whole run so each object costs a pipe round trip, not a fork.
struct CatFile {
    child: Child,
    input: BufWriter<ChildStdin>,
    output: BufReader<ChildStdout>,
    contents: bool,
}

impl CatFile {
    fn new(git_dir: &Path, contents: bool) -> Result<CatFile> {
        let mut child = git(git_dir)
            .arg("cat-file")
            .arg(if contents { "--batch" } else { "--batch-check" })
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(git_missing)?;
        let input = BufWriter::new(child.stdin.take().expect("piped stdin"));
        let output = BufReader::new(child.stdout.take().expect("piped stdout"));
        Ok(CatFile {
            child,
            input,
            output,
            contents,
        })
    }

    /// `None` when git does not have the object.
    fn read(&mut self, sha: &str) -> Result<Option<(Kind, Vec<u8>)>> {
        writeln!(self.input, "{sha}")?;
        self.input.flush()?;
        let mut line = String::new();
        if self.output.read_line(&mut line)? == 0 {
            return Err(Fail::new(CODE, "git cat-file stopped answering"));
        }
        let line = line.trim_end();
        if line.ends_with(" missing") || line.ends_with(" ambiguous") {
            return Ok(None);
        }
        let mut parts = line.split(' ');
        let _sha = parts.next();
        let kind = parts
            .next()
            .and_then(Kind::parse)
            .ok_or_else(|| Fail::new(CODE, format!("git cat-file said: {line}")))?;
        if !self.contents {
            return Ok(Some((kind, Vec::new())));
        }
        let size: usize = parts
            .next()
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| Fail::new(CODE, format!("git cat-file said: {line}")))?;
        let mut data = vec![0u8; size];
        self.output.read_exact(&mut data)?;
        let mut newline = [0u8; 1];
        self.output.read_exact(&mut newline)?;
        Ok(Some((kind, data)))
    }

    fn has(&mut self, sha: &str) -> Result<bool> {
        Ok(self.read(sha)?.is_some())
    }
}

impl Drop for CatFile {
    fn drop(&mut self) {
        let _ = self.input.flush();
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn sha1_hex(kind: Kind, data: &[u8]) -> String {
    let mut h = sha1_smol::Sha1::new();
    h.update(format!("{} {}\0", kind.name(), data.len()).as_bytes());
    h.update(data);
    h.digest().to_string()
}

fn hex20(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(40);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn unhex20(text: &str) -> Result<[u8; 20]> {
    let bad = || Fail::new(CODE, format!("not a SHA-1: {text}"));
    if text.len() != 40 {
        return Err(bad());
    }
    let mut out = [0u8; 20];
    for (i, o) in out.iter_mut().enumerate() {
        *o = u8::from_str_radix(&text[2 * i..2 * i + 2], 16).map_err(|_| bad())?;
    }
    Ok(out)
}

// ---------------------------------------------------------- the maps

struct Maps {
    root: PathBuf,
}

impl Maps {
    fn new(common: &Path) -> Maps {
        Maps {
            root: common.join("git"),
        }
    }

    fn path(&self, dir: &str, key: &str) -> PathBuf {
        self.root.join(dir).join(&key[..2]).join(&key[2..])
    }

    fn read(&self, dir: &str, key: &str) -> Option<String> {
        fs::read_to_string(self.path(dir, key))
            .ok()
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
    }

    fn speedrun_of(&self, sha: &str) -> Option<ObjectId> {
        self.read("g2s", sha)
            .and_then(|t| ObjectId::from_hex(&t).ok())
    }

    fn git_of(&self, id: &ObjectId) -> Option<String> {
        self.read("s2g", &id.to_hex()).filter(|t| t.len() == 40)
    }

    fn write_one(&self, dir: &str, key: &str, value: &str) -> Result<()> {
        let path = self.path(dir, key);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension(format!("tmp{}", std::process::id()));
        fs::write(&tmp, value)?;
        fs::rename(&tmp, &path)?;
        Ok(())
    }

    fn put(&self, sha: &str, id: &ObjectId) -> Result<()> {
        let hex = id.to_hex();
        self.write_one("g2s", sha, &hex)?;
        self.write_one("s2g", &hex, sha)?;
        Ok(())
    }
}

// ------------------------------------------------------- git formats

/// A parsed git tree entry: mode as written, name bytes, SHA-1.
struct GitEntry {
    mode: u32,
    name: Vec<u8>,
    sha: [u8; 20],
}

fn parse_tree(raw: &[u8]) -> Result<Vec<GitEntry>> {
    let bad = || Fail::new(CODE, "malformed git tree");
    let mut out = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        let sp = raw[i..].iter().position(|&b| b == b' ').ok_or_else(bad)? + i;
        let mode_text = std::str::from_utf8(&raw[i..sp]).map_err(|_| bad())?;
        let mode = u32::from_str_radix(mode_text, 8).map_err(|_| bad())?;
        let nul = raw[sp + 1..].iter().position(|&b| b == 0).ok_or_else(bad)? + sp + 1;
        let name = raw[sp + 1..nul].to_vec();
        if raw.len() < nul + 21 {
            return Err(bad());
        }
        let mut sha = [0u8; 20];
        sha.copy_from_slice(&raw[nul + 1..nul + 21]);
        out.push(GitEntry { mode, name, sha });
        i = nul + 21;
    }
    Ok(out)
}

/// Git's tree order: names compared as bytes, a directory as if it
/// ended in '/'.
fn git_tree_bytes(entries: &mut [GitEntry]) -> Vec<u8> {
    fn key(e: &GitEntry) -> Vec<u8> {
        let mut k = e.name.clone();
        if e.mode == 0o040000 {
            k.push(b'/');
        }
        k
    }
    entries.sort_by_key(key);
    let mut out = Vec::new();
    for e in entries.iter() {
        out.extend_from_slice(format!("{:o} ", e.mode).as_bytes());
        out.extend_from_slice(&e.name);
        out.push(0);
        out.extend_from_slice(&e.sha);
    }
    out
}

/// A commit's `tree` and `parent` SHA-1s, and the bytes after them.
fn split_commit(raw: &[u8]) -> Result<(String, Vec<String>, Vec<u8>)> {
    let bad = || Fail::new(CODE, "malformed git commit");
    let mut pos = 0;
    let mut line = |prefix: &str| -> Option<String> {
        let rest = &raw[pos..];
        if !rest.starts_with(prefix.as_bytes()) || rest.len() < prefix.len() + 41 {
            return None;
        }
        let sha = std::str::from_utf8(&rest[prefix.len()..prefix.len() + 40]).ok()?;
        if rest[prefix.len() + 40] != b'\n' {
            return None;
        }
        pos += prefix.len() + 41;
        Some(sha.to_string())
    };
    let tree = line("tree ").ok_or_else(bad)?;
    let mut parents = Vec::new();
    while let Some(p) = line("parent ") {
        parents.push(p);
    }
    Ok((tree, parents, raw[pos..].to_vec()))
}

/// The tag's target SHA-1 and the bytes after its `object` line.
fn split_tag(raw: &[u8]) -> Result<(String, Vec<u8>)> {
    let bad = || Fail::new(CODE, "malformed git tag");
    if !raw.starts_with(b"object ") || raw.len() < 48 || raw[47] != b'\n' {
        return Err(bad());
    }
    let sha = std::str::from_utf8(&raw[7..47]).map_err(|_| bad())?;
    Ok((sha.to_string(), raw[48..].to_vec()))
}

/// The readable copy of a git commit's author and message that
/// speedrun's own commands show.
fn describe_commit(rest: &[u8]) -> (String, i64, String) {
    let text = String::from_utf8_lossy(rest);
    let (headers, message) = match text.find("\n\n") {
        Some(i) => (&text[..i], text[i + 2..].to_string()),
        None => (text.as_ref(), String::new()),
    };
    let mut author = String::from("unknown");
    let mut time = 0i64;
    for line in headers.lines() {
        if let Some(a) = line.strip_prefix("author ") {
            if let Some(end) = a.rfind('>') {
                author = a[..=end].to_string();
                time = a[end + 1..]
                    .split_whitespace()
                    .next()
                    .and_then(|t| t.parse().ok())
                    .unwrap_or(0);
            } else {
                author = a.to_string();
            }
            break;
        }
    }
    (author, time, message)
}

/// Git bytes for a commit speedrun made itself (a snapshot pushed by
/// a speedrun client): author and committer from its author line,
/// UTC. Deterministic, so the same snapshot always exports to the
/// same SHA-1.
fn synth_commit(c: &Commit, tree: &str, parents: &[String]) -> Vec<u8> {
    let ident = crate::git::format_ident(&c.author, c.time);
    let mut out = format!("tree {tree}\n");
    for p in parents {
        out.push_str(&format!("parent {p}\n"));
    }
    out.push_str(&format!("author {ident}\ncommitter {ident}\n\n"));
    out.push_str(&c.message);
    if !c.message.ends_with('\n') {
        out.push('\n');
    }
    out.into_bytes()
}

// -------------------------------------------------------------- refs

fn ref_file(common: &Path, name: &str) -> PathBuf {
    common.join("refs/git").join(name)
}

/// Every ref under `refs/git`, by full git name.
fn read_git_refs(common: &Path) -> Result<BTreeMap<String, ObjectId>> {
    let base = common.join("refs/git");
    let mut out = BTreeMap::new();
    let mut stack = vec![base.clone()];
    while let Some(dir) = stack.pop() {
        let Ok(rd) = fs::read_dir(&dir) else { continue };
        for entry in rd {
            let entry = entry?;
            let path = entry.path();
            if entry.file_type()?.is_dir() {
                stack.push(path);
                continue;
            }
            let name = path
                .strip_prefix(&base)
                .map_err(|_| Fail::new(CODE, "ref outside refs/git"))?
                .to_string_lossy()
                .into_owned();
            if name.contains(".tmp") {
                continue;
            }
            if let Ok(id) = ObjectId::from_hex(&fs::read_to_string(&path)?) {
                out.insert(name, id);
            }
        }
    }
    Ok(out)
}

fn valid_ref_name(name: &str) -> bool {
    name.starts_with("refs/")
        && !name
            .split('/')
            .any(|p| p.is_empty() || p == "." || p == "..")
        && !name.contains(".tmp")
}

fn remove_ref(common: &Path, name: &str) -> Result<()> {
    let path = ref_file(common, name);
    if path.exists() {
        fs::remove_file(&path)?;
    }
    // Drop directories the ref leaves empty, up to refs/git.
    let base = common.join("refs/git");
    let mut dir = path.parent().map(Path::to_path_buf);
    while let Some(d) = dir {
        if d == base || fs::remove_dir(&d).is_err() {
            break;
        }
        dir = d.parent().map(Path::to_path_buf);
    }
    Ok(())
}

/// HEAD as the store keeps it: a branch name (`refs/heads/x`) or a
/// detached speedrun id.
enum Head {
    Branch(String),
    Detached(ObjectId),
}

fn read_head(common: &Path) -> Option<Head> {
    let text = fs::read_to_string(common.join("git-head")).ok()?;
    let text = text.trim();
    if let Some(r) = text.strip_prefix("ref: ") {
        return Some(Head::Branch(r.to_string()));
    }
    ObjectId::from_hex(text).ok().map(Head::Detached)
}

fn write_head(common: &Path, head: &Head) -> Result<()> {
    let text = match head {
        Head::Branch(r) => format!("ref: {r}\n"),
        Head::Detached(id) => format!("{}\n", id.to_hex()),
    };
    let path = common.join("git-head");
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, text)?;
    fs::rename(&tmp, &path)?;
    Ok(())
}

fn load_branch_map(common: &Path) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    if let Ok(text) = fs::read_to_string(common.join("git-map")) {
        for line in text.lines() {
            if let Some((b, w)) = line.split_once('\t') {
                out.insert(b.trim().to_string(), w.trim().to_string());
            }
        }
    }
    out
}

fn save_branch_map(common: &Path, map: &BTreeMap<String, String>) -> Result<()> {
    let mut text = String::new();
    for (b, w) in map {
        text.push_str(&format!("{b}\t{w}\n"));
    }
    let path = common.join("git-map");
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, text)?;
    fs::rename(&tmp, &path)?;
    Ok(())
}

fn read_workspaces(common: &Path) -> Result<BTreeMap<String, ObjectId>> {
    let mut out = BTreeMap::new();
    let Ok(rd) = fs::read_dir(common.join("refs/workspaces")) else {
        return Ok(out);
    };
    for entry in rd {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if let Ok(id) = ObjectId::from_hex(&fs::read_to_string(entry.path())?) {
            out.insert(name, id);
        }
    }
    Ok(out)
}

/// Branches as workspaces, so `speedrun clone` of the store has one
/// per branch: HEAD's branch is `main`, the rest keep their name
/// with anything a workspace name may not hold replaced. Workspaces
/// whose branch is gone are removed.
fn derive_workspaces(common: &Path, refs: &BTreeMap<String, ObjectId>) -> Result<()> {
    let head_branch = match read_head(common) {
        Some(Head::Branch(r)) => r.strip_prefix("refs/heads/").map(str::to_string),
        _ => None,
    };
    let old = load_branch_map(common);
    let mut map: BTreeMap<String, String> = BTreeMap::new();
    let mut used: BTreeSet<String> = BTreeSet::new();
    let branches: Vec<(String, ObjectId)> = refs
        .iter()
        .filter_map(|(r, id)| r.strip_prefix("refs/heads/").map(|b| (b.to_string(), *id)))
        .filter(|(_, id)| id_is_commit(common, id))
        .collect();
    if let Some(h) = &head_branch {
        if branches.iter().any(|(b, _)| b == h) {
            map.insert(h.clone(), "main".to_string());
            used.insert("main".to_string());
        }
    }
    // Keep earlier names stable, then name the new branches.
    for (b, _) in &branches {
        if map.contains_key(b) {
            continue;
        }
        if let Some(w) = old.get(b) {
            if !used.contains(w) && w != "main" {
                used.insert(w.clone());
                map.insert(b.clone(), w.clone());
            }
        }
    }
    for (b, _) in &branches {
        if !map.contains_key(b) {
            let w = crate::git::sanitize_workspace(b, &mut used);
            map.insert(b.clone(), w);
        }
    }
    let dir = common.join("refs/workspaces");
    fs::create_dir_all(&dir)?;
    let wanted: BTreeSet<&String> = map.values().collect();
    for (ws, _) in read_workspaces(common)? {
        if !wanted.contains(&ws) {
            let _ = fs::remove_file(dir.join(&ws));
        }
    }
    for (b, id) in &branches {
        let ws = &map[b];
        if read_workspaces(common)?.get(ws) != Some(id) {
            write_ref(&dir.join(ws), *id)?;
        }
    }
    save_branch_map(common, &map)
}

fn id_is_commit(common: &Path, id: &ObjectId) -> bool {
    let mut store = FsStore::new(common);
    matches!(store.get(id), Ok(Some(Object::Commit(_))))
}

/// Hold `git/lock` for the life of the value.
pub struct Lock(fs::File);

pub fn lock(common: &Path) -> Result<Lock> {
    fs::create_dir_all(common.join("git"))?;
    let file = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(common.join("git/lock"))?;
    file.lock()?;
    Ok(Lock(file))
}

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}

/// Create a bare store at `common` (idempotent).
pub fn init_store(common: &Path) -> Result<()> {
    init_common(common)?;
    fs::create_dir_all(common.join("refs/git"))?;
    fs::create_dir_all(common.join("git"))?;
    Ok(())
}

// ------------------------------------------------------------ import

struct Importer<'a> {
    common: &'a Path,
    store: FsStore,
    maps: Maps,
    cat: CatFile,
    objects: usize,
}

enum Pending {
    Tree(Vec<GitEntry>, Vec<u8>),
    Commit(String, Vec<String>, Vec<u8>),
    Tag(String, Vec<u8>),
}

impl Importer<'_> {
    /// The speedrun id of git object `sha`, importing it and
    /// everything it reaches that is not imported yet. Iterative:
    /// a long history must not exhaust the stack.
    fn resolve(&mut self, root: &str) -> Result<ObjectId> {
        if let Some(id) = self.maps.speedrun_of(root) {
            return Ok(id);
        }
        let mut stack: Vec<(String, Option<Pending>)> = vec![(root.to_string(), None)];
        while let Some((sha, pending)) = stack.pop() {
            if self.maps.speedrun_of(&sha).is_some() {
                continue;
            }
            match pending {
                None => {
                    let (kind, raw) = self.cat.read(&sha)?.ok_or_else(|| {
                        Fail::new(CODE, format!("git object {sha} is missing"))
                            .help("the git repository is incomplete (shallow or corrupt)")
                    })?;
                    let (pending, children) = match kind {
                        Kind::Blob => {
                            let id = blob_from_data(&mut self.store, &raw)?;
                            self.maps.put(&sha, &id)?;
                            self.objects += 1;
                            continue;
                        }
                        Kind::Tree => {
                            let entries = parse_tree(&raw)?;
                            let children: Vec<String> = entries
                                .iter()
                                .filter(|e| e.mode != MODE_GITLINK)
                                .map(|e| hex20(&e.sha))
                                .collect();
                            (Pending::Tree(entries, raw), children)
                        }
                        Kind::Commit => {
                            let (tree, parents, rest) = split_commit(&raw)?;
                            let mut children = parents.clone();
                            children.push(tree.clone());
                            (Pending::Commit(tree, parents, rest), children)
                        }
                        Kind::Tag => {
                            let (target, rest) = split_tag(&raw)?;
                            (Pending::Tag(target.clone(), rest), vec![target])
                        }
                    };
                    stack.push((sha, Some(pending)));
                    for c in children {
                        if self.maps.speedrun_of(&c).is_none() {
                            stack.push((c, None));
                        }
                    }
                }
                Some(p) => {
                    let id = self.build(&sha, p)?;
                    self.maps.put(&sha, &id)?;
                    self.objects += 1;
                }
            }
        }
        self.maps
            .speedrun_of(root)
            .ok_or_else(|| Fail::new(CODE, format!("could not import {root}")))
    }

    fn mapped(&self, sha: &str) -> Result<ObjectId> {
        self.maps
            .speedrun_of(sha)
            .ok_or_else(|| Fail::new(CODE, format!("{sha} was not imported first")))
    }

    fn build(&mut self, sha: &str, pending: Pending) -> Result<ObjectId> {
        let object = match pending {
            Pending::Tree(mut entries, raw) => {
                // Only trees git itself would write survive the
                // round trip; refuse the rest rather than change a
                // SHA-1 behind the owner's back.
                if git_tree_bytes(&mut entries) != raw {
                    return Err(Fail::new(
                        CODE,
                        format!("git tree {sha} is not in canonical form"),
                    )
                    .help("git fsck names the problem (zero-padded mode or unsorted entries)"));
                }
                let mut out = Vec::with_capacity(entries.len());
                for e in &entries {
                    let name = String::from_utf8(e.name.clone()).map_err(|_| {
                        Fail::new(
                            CODE,
                            format!("tree {sha} has a file name that is not UTF-8"),
                        )
                    })?;
                    let id = if e.mode == MODE_GITLINK {
                        ObjectId::gitlink_id(&e.sha)
                    } else {
                        self.mapped(&hex20(&e.sha))?
                    };
                    out.push(TreeEntry {
                        name,
                        mode: e.mode,
                        id,
                    });
                }
                out.sort_by(|a, b| a.name.cmp(&b.name));
                Object::Tree(out)
            }
            Pending::Commit(tree, parents, rest) => {
                let (author, time, message) = describe_commit(&rest);
                let mut ids = Vec::with_capacity(parents.len());
                for p in &parents {
                    ids.push(self.mapped(p)?);
                }
                Object::Commit(Commit {
                    tree: self.mapped(&tree)?,
                    parents: ids,
                    message,
                    author,
                    time,
                    git: Some(rest),
                })
            }
            Pending::Tag(target, raw) => Object::Tag(Tag {
                target: self.mapped(&target)?,
                raw,
            }),
        };
        Ok(self.store.put(&object)?)
    }
}

/// Make the store's refs match git repository `git_dir`, importing
/// whatever objects it does not hold yet. Safe to run after every
/// push: objects already imported cost one map lookup each, and the
/// walk stops at them.
pub fn import(common: &Path, git_dir: &Path) -> Result<Report> {
    init_store(common)?;
    let _lock = lock(common)?;
    import_locked(common, git_dir)
}

/// [`import`] for a caller that holds [`lock`].
pub fn import_locked(common: &Path, git_dir: &Path) -> Result<Report> {
    let listed = git_text(
        git_dir,
        &["for-each-ref", "--format=%(objectname) %(refname)"],
    )?
    .ok_or_else(|| {
        Fail::new(
            CODE,
            format!("{} is not a git repository", git_dir.display()),
        )
    })?;
    let mut tips: Vec<(String, String)> = Vec::new();
    for line in listed.lines() {
        if let Some((sha, name)) = line.split_once(' ') {
            if valid_ref_name(name) {
                tips.push((name.to_string(), sha.to_string()));
            }
        }
    }
    let head_ref = git_text(git_dir, &["symbolic-ref", "-q", "HEAD"])?
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let mut importer = Importer {
        common,
        store: FsStore::new(common),
        maps: Maps::new(common),
        cat: CatFile::new(git_dir, true)?,
        objects: 0,
    };
    let mut refs: BTreeMap<String, ObjectId> = BTreeMap::new();
    for (name, sha) in &tips {
        refs.insert(name.clone(), importer.resolve(sha)?);
    }
    let head = match head_ref {
        Some(r) => Head::Branch(r),
        None => match git_text(git_dir, &["rev-parse", "-q", "--verify", "HEAD"])? {
            Some(sha) => Head::Detached(importer.resolve(sha.trim())?),
            None => Head::Branch("refs/heads/main".to_string()),
        },
    };
    let objects = importer.objects;
    let common = importer.common;

    let old = read_git_refs(common)?;
    let mut changed = 0;
    for (name, id) in &refs {
        if old.get(name) != Some(id) {
            let path = ref_file(common, name);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            write_ref(&path, *id)?;
            changed += 1;
        }
    }
    for name in old.keys() {
        if !refs.contains_key(name) {
            remove_ref(common, name)?;
            changed += 1;
        }
    }
    write_head(common, &head)?;
    derive_workspaces(common, &refs)?;
    Ok(Report {
        refs: refs.len(),
        objects,
        refs_changed: changed,
    })
}

// ------------------------------------------------------------ export

/// An undeltified pack, written to a temporary file as objects come
/// and handed to `git index-pack` at the end.
struct PackWriter {
    path: PathBuf,
    body: BufWriter<fs::File>,
    count: u32,
}

impl PackWriter {
    fn new(git_dir: &Path) -> Result<PackWriter> {
        let dir = git_dir.join("objects/pack");
        fs::create_dir_all(&dir)?;
        let path = dir.join(format!("tmp_speedrun_{}.body", std::process::id()));
        let body = BufWriter::new(fs::File::create(&path)?);
        Ok(PackWriter {
            path,
            body,
            count: 0,
        })
    }

    fn add(&mut self, kind: Kind, data: &[u8]) -> Result<()> {
        let mut size = data.len() as u64;
        let mut first = ((kind as u8) << 4) | (size & 0x0f) as u8;
        size >>= 4;
        let mut header = Vec::with_capacity(10);
        if size > 0 {
            first |= 0x80;
        }
        header.push(first);
        while size > 0 {
            let mut b = (size & 0x7f) as u8;
            size >>= 7;
            if size > 0 {
                b |= 0x80;
            }
            header.push(b);
        }
        self.body.write_all(&header)?;
        self.body
            .write_all(&miniz_oxide::deflate::compress_to_vec_zlib(data, 1))?;
        self.count += 1;
        Ok(())
    }

    /// Stream header, body and checksum into `git index-pack`.
    fn finish(mut self, git_dir: &Path) -> Result<usize> {
        self.body.flush()?;
        let count = self.count;
        let path = self.path.clone();
        let result = (|| -> Result<()> {
            if count == 0 {
                return Ok(());
            }
            let mut child = git(git_dir)
                .args(["index-pack", "--stdin"])
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .spawn()
                .map_err(git_missing)?;
            {
                let mut input = BufWriter::new(child.stdin.take().expect("piped stdin"));
                let mut sha = sha1_smol::Sha1::new();
                let mut header = Vec::from(&b"PACK"[..]);
                header.extend_from_slice(&2u32.to_be_bytes());
                header.extend_from_slice(&count.to_be_bytes());
                sha.update(&header);
                input.write_all(&header)?;
                let mut file = fs::File::open(&path)?;
                let mut buf = vec![0u8; 1 << 16];
                loop {
                    let n = file.read(&mut buf)?;
                    if n == 0 {
                        break;
                    }
                    sha.update(&buf[..n]);
                    input.write_all(&buf[..n])?;
                }
                input.write_all(&sha.digest().bytes())?;
                input.flush()?;
            }
            let out = child.wait_with_output()?;
            if !out.status.success() {
                return Err(Fail::new(CODE, "git index-pack refused the export")
                    .help(String::from_utf8_lossy(&out.stderr).trim().to_string()));
            }
            Ok(())
        })();
        let _ = fs::remove_file(&path);
        result?;
        Ok(count as usize)
    }
}

impl Drop for PackWriter {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

struct Exporter {
    store: FsStore,
    maps: Maps,
    check: CatFile,
    pack: Option<PackWriter>,
    /// SHA-1s written in this run (git does not have them until the
    /// pack is indexed).
    written: HashMap<ObjectId, String>,
}

impl Exporter {
    /// The SHA-1 of an object git already has, or `None`.
    fn present(&mut self, id: &ObjectId) -> Result<Option<String>> {
        if let Some(sha) = self.written.get(id) {
            return Ok(Some(sha.clone()));
        }
        if let Some(sha) = self.maps.git_of(id) {
            if self.check.has(&sha)? {
                return Ok(Some(sha));
            }
        }
        Ok(None)
    }

    /// Children (speedrun ids) an object needs exported first.
    fn children(object: &Object) -> Vec<ObjectId> {
        match object {
            Object::Tree(entries) => entries
                .iter()
                .filter(|e| e.mode != MODE_GITLINK)
                .map(|e| e.id)
                .collect(),
            Object::Commit(c) => {
                let mut v = c.parents.clone();
                v.push(c.tree);
                v
            }
            Object::Tag(t) => vec![t.target],
            _ => Vec::new(),
        }
    }

    fn sha_of(&self, id: &ObjectId) -> Result<String> {
        self.written
            .get(id)
            .cloned()
            .or_else(|| self.maps.git_of(id))
            .ok_or_else(|| Fail::new(CODE, format!("{} has no git SHA-1 yet", id.short())))
    }

    fn export(&mut self, root: ObjectId) -> Result<String> {
        if let Some(sha) = self.present(&root)? {
            return Ok(sha);
        }
        let mut stack: Vec<(ObjectId, Option<Object>)> = vec![(root, None)];
        while let Some((id, loaded)) = stack.pop() {
            if self.written.contains_key(&id) {
                continue;
            }
            match loaded {
                None => {
                    if self.present(&id)?.is_some() {
                        continue;
                    }
                    let object = get_or_err(&mut self.store, &id)?;
                    let children = Self::children(&object);
                    stack.push((id, Some(object)));
                    for c in children {
                        stack.push((c, None));
                    }
                }
                Some(object) => {
                    let (kind, data) = self.git_bytes(&id, &object)?;
                    let sha = sha1_hex(kind, &data);
                    if let Some(pack) = self.pack.as_mut() {
                        pack.add(kind, &data)?;
                    }
                    self.maps.put(&sha, &id)?;
                    self.written.insert(id, sha);
                }
            }
        }
        self.sha_of(&root)
    }

    fn git_bytes(&mut self, id: &ObjectId, object: &Object) -> Result<(Kind, Vec<u8>)> {
        Ok(match object {
            Object::Blob(_) => (Kind::Blob, blob_bytes(&mut self.store, id)?),
            Object::Tree(entries) => {
                let mut git_entries = Vec::with_capacity(entries.len());
                for e in entries {
                    let sha = if e.mode == MODE_GITLINK {
                        e.id.as_gitlink().ok_or_else(|| {
                            Fail::new(CODE, format!("bad gitlink in tree {}", id.short()))
                        })?
                    } else {
                        unhex20(&self.sha_of(&e.id)?)?
                    };
                    git_entries.push(GitEntry {
                        mode: e.mode,
                        name: e.name.as_bytes().to_vec(),
                        sha,
                    });
                }
                (Kind::Tree, git_tree_bytes(&mut git_entries))
            }
            Object::Commit(c) => {
                let tree = self.sha_of(&c.tree)?;
                let mut parents = Vec::with_capacity(c.parents.len());
                for p in &c.parents {
                    parents.push(self.sha_of(p)?);
                }
                let data = match &c.git {
                    Some(rest) => {
                        let mut out = format!("tree {tree}\n").into_bytes();
                        for p in &parents {
                            out.extend_from_slice(format!("parent {p}\n").as_bytes());
                        }
                        out.extend_from_slice(rest);
                        out
                    }
                    None => synth_commit(c, &tree, &parents),
                };
                (Kind::Commit, data)
            }
            Object::Tag(t) => {
                let target = self.sha_of(&t.target)?;
                let mut out = format!("object {target}\n").into_bytes();
                out.extend_from_slice(&t.raw);
                (Kind::Tag, out)
            }
            Object::Chunk(_) => {
                return Err(Fail::new(
                    CODE,
                    format!("{} is a chunk, not a git object", id.short()),
                ))
            }
        })
    }
}

/// Workspaces that moved since the last import (a speedrun client
/// pushed) move their branch in `refs/git`. A workspace with no
/// branch yet becomes a branch of its own name.
fn fold_workspaces(common: &Path) -> Result<usize> {
    let map = load_branch_map(common);
    let mut by_ws: BTreeMap<String, String> = BTreeMap::new();
    for (b, w) in &map {
        by_ws.insert(w.clone(), b.clone());
    }
    let head_branch = match read_head(common) {
        Some(Head::Branch(r)) => r.strip_prefix("refs/heads/").map(str::to_string),
        _ => None,
    };
    let refs = read_git_refs(common)?;
    let mut moved = 0;
    let mut new_map = map.clone();
    for (ws, id) in read_workspaces(common)? {
        let branch = match by_ws.get(&ws) {
            Some(b) => b.clone(),
            None if ws == "main" => head_branch.clone().unwrap_or_else(|| "main".into()),
            None => ws.clone(),
        };
        let name = format!("refs/heads/{branch}");
        if refs.get(&name) != Some(&id) {
            let path = ref_file(common, &name);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            write_ref(&path, id)?;
            new_map.insert(branch, ws);
            moved += 1;
        }
    }
    if new_map != map {
        save_branch_map(common, &new_map)?;
    }
    Ok(moved)
}

/// Make git repository `git_dir` match the store: write every object
/// git lacks (one pack), then set its refs and HEAD to the store's.
/// A `git_dir` that does not exist is created bare, which is how a
/// lost or deleted git side is rebuilt.
pub fn export(common: &Path, git_dir: &Path) -> Result<Report> {
    if !common.join("objects").is_dir() {
        return Err(Fail::new(
            CODE,
            format!("{} is not a speedrun store", common.display()),
        ));
    }
    let _lock = lock(common)?;
    // Whatever git took since the last import comes in first, so an
    // export never moves a git ref back. Workspaces are written only
    // by `speedrun serve receive`, which imports, moves and exports
    // under one hold of the lock.
    if git_dir.join("objects").is_dir() {
        import_locked(common, git_dir)?;
    }
    export_locked(common, git_dir)
}

/// [`export`] for a caller that holds [`lock`].
pub fn export_locked(common: &Path, git_dir: &Path) -> Result<Report> {
    fold_workspaces(common)?;
    if !git_dir.join("objects").is_dir() {
        fs::create_dir_all(git_dir)?;
        let out = Command::new("git")
            .args(["init", "--bare", "-q"])
            .arg(git_dir)
            .output()
            .map_err(git_missing)?;
        if !out.status.success() {
            return Err(Fail::new(CODE, "git init --bare failed")
                .help(String::from_utf8_lossy(&out.stderr).trim().to_string()));
        }
    }
    let refs = read_git_refs(common)?;
    let mut exporter = Exporter {
        store: FsStore::new(common),
        maps: Maps::new(common),
        check: CatFile::new(git_dir, false)?,
        pack: Some(PackWriter::new(git_dir)?),
        written: HashMap::new(),
    };
    let mut shas: BTreeMap<String, String> = BTreeMap::new();
    for (name, id) in &refs {
        shas.insert(name.clone(), exporter.export(*id)?);
    }
    let head = read_head(common);
    let detached = match &head {
        Some(Head::Detached(id)) => Some(exporter.export(*id)?),
        _ => None,
    };
    let pack = exporter.pack.take().expect("pack writer");
    drop(exporter);
    let objects = pack.finish(git_dir)?;

    // Refs: one transaction, so a reader never sees half an export.
    let current = git_text(
        git_dir,
        &["for-each-ref", "--format=%(objectname) %(refname)"],
    )?
    .unwrap_or_default();
    let mut have: BTreeMap<String, String> = BTreeMap::new();
    for line in current.lines() {
        if let Some((sha, name)) = line.split_once(' ') {
            have.insert(name.to_string(), sha.to_string());
        }
    }
    let mut script = String::new();
    let mut changed = 0;
    for (name, sha) in &shas {
        if have.get(name) != Some(sha) {
            script.push_str(&format!("update {name} {sha}\n"));
            changed += 1;
        }
    }
    for name in have.keys() {
        if !shas.contains_key(name) {
            script.push_str(&format!("delete {name}\n"));
            changed += 1;
        }
    }
    if !script.is_empty() {
        let mut child = git(git_dir)
            .args(["update-ref", "--stdin"])
            .stdin(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(git_missing)?;
        child
            .stdin
            .take()
            .expect("piped stdin")
            .write_all(script.as_bytes())?;
        let out = child.wait_with_output()?;
        if !out.status.success() {
            return Err(Fail::new(CODE, "git update-ref refused the export")
                .help(String::from_utf8_lossy(&out.stderr).trim().to_string()));
        }
    }
    match (head, detached) {
        (Some(Head::Branch(r)), _) => {
            git(git_dir)
                .args(["symbolic-ref", "HEAD", &r])
                .output()
                .map_err(git_missing)?;
        }
        (_, Some(sha)) => {
            git(git_dir)
                .args(["update-ref", "--no-deref", "HEAD", &sha])
                .output()
                .map_err(git_missing)?;
        }
        _ => {}
    }
    Ok(Report {
        refs: shas.len(),
        objects,
        refs_changed: changed,
    })
}

/// Every speedrun id the mirror's refs and HEAD hold, for gc and
/// verify roots.
pub fn roots(common: &Path) -> Result<Vec<ObjectId>> {
    let mut out: Vec<ObjectId> = read_git_refs(common)?.into_values().collect();
    if let Some(Head::Detached(id)) = read_head(common) {
        out.push(id);
    }
    Ok(out)
}
