//! speedrun over HTTP(S): what LosOS Repos serves and how the CLI
//! talks to it.
//!
//! Three calls below a repository's address (`https://<box>/git/<owner>/<name>`):
//!
//! ```text
//! GET  …/speedrun/refs     "<workspace> <id>" per line
//! POST …/speedrun/upload   "want <id>" and "have <id>" lines in, a pack out
//! POST …/speedrun/receive  "update <workspace> <old|-> <new>" lines, a
//!                          blank line and a pack in; "ok <ws>" or
//!                          "ng <ws> <reason>" per update out
//! ```
//!
//! A pack is `SRP1`, then per object its 32-byte id, a big-endian u32
//! length and the object's stored bytes, then 32 zero bytes. The
//! receiver hashes every object before keeping it.
//!
//! The server half is `speedrun serve refs|upload|receive --store
//! <dir>`, stdin to stdout, which the server pipes HTTP through as it
//! does `git upload-pack --stateless-rpc`. The client half runs curl,
//! so TLS, proxies and certificates are curl's, and asks `git
//! credential` for a password when the server wants one, so `losos
//! repos credential` (or any git helper) signs speedrun in too.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{BufRead, BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use speedrun_core::hash::ObjectId;
use speedrun_core::store::Store;
use speedrun_core::sync::{is_ancestor, plan_transfer, plan_transfer_multi, reachable_multi};
use tracing::info;

use crate::error::{Fail, Result};
use crate::repo::{ensure_snapshot, init_common, merge_into, FsStore, MergeKind, Repo};

const MAGIC: &[u8; 4] = b"SRP1";
const CODE: &str = "speedrun::http";

pub fn is_url(target: &str) -> bool {
    target.starts_with("https://") || target.starts_with("http://")
}

// ------------------------------------------------------------- packs

fn write_pack<W: Write>(store: &FsStore, plan: &[ObjectId], out: &mut W) -> Result<u64> {
    out.write_all(MAGIC)?;
    let mut bytes = 0u64;
    for id in plan {
        let raw = store
            .raw_bytes(id)?
            .ok_or_else(|| Fail::new(CODE, format!("object {} is missing", id.short())))?;
        out.write_all(&id.0)?;
        out.write_all(&(raw.len() as u32).to_be_bytes())?;
        out.write_all(&raw)?;
        bytes += raw.len() as u64;
    }
    out.write_all(&[0u8; 32])?;
    Ok(bytes)
}

/// Read a pack into `store`; returns objects and bytes.
fn read_pack<R: Read>(store: &mut FsStore, input: &mut R) -> Result<(usize, u64)> {
    let bad = || Fail::new(CODE, "the pack is cut short or malformed");
    let mut magic = [0u8; 4];
    input.read_exact(&mut magic).map_err(|_| bad())?;
    if &magic != MAGIC {
        return Err(bad());
    }
    let mut count = 0;
    let mut bytes = 0u64;
    let mut buf = Vec::new();
    loop {
        let mut id = [0u8; 32];
        input.read_exact(&mut id).map_err(|_| bad())?;
        if id == [0u8; 32] {
            break;
        }
        let mut len = [0u8; 4];
        input.read_exact(&mut len).map_err(|_| bad())?;
        let len = u32::from_be_bytes(len) as usize;
        buf.resize(len, 0);
        input.read_exact(&mut buf).map_err(|_| bad())?;
        bytes += store.put_raw(&ObjectId(id), &buf)?;
        count += 1;
    }
    Ok((count, bytes))
}

fn workspace_refs(common: &Path) -> BTreeMap<String, ObjectId> {
    let mut out = BTreeMap::new();
    if let Ok(rd) = fs::read_dir(common.join("refs/workspaces")) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if name.ends_with(".tmp") {
                continue;
            }
            if let Ok(id) = fs::read_to_string(e.path())
                .map_err(|_| ())
                .and_then(|t| ObjectId::from_hex(&t).map_err(|_| ()))
            {
                out.insert(name, id);
            }
        }
    }
    out
}

fn parse_refs(text: &str) -> BTreeMap<String, ObjectId> {
    text.lines()
        .filter_map(|l| l.split_once(' '))
        .filter_map(|(w, h)| ObjectId::from_hex(h).ok().map(|id| (w.to_string(), id)))
        .collect()
}

// ------------------------------------------------------------ server

pub fn serve_refs(common: &Path) -> Result<()> {
    let mut out = BufWriter::new(std::io::stdout().lock());
    for (ws, id) in workspace_refs(common) {
        writeln!(out, "{ws} {}", id.to_hex())?;
    }
    out.flush()?;
    Ok(())
}

pub fn serve_upload(common: &Path) -> Result<()> {
    let mut store = FsStore::new(common);
    let mut wants = Vec::new();
    let mut haves = Vec::new();
    for line in BufReader::new(std::io::stdin().lock()).lines() {
        let line = line?;
        if let Some(h) = line.strip_prefix("want ") {
            let id = ObjectId::from_hex(h)?;
            if !store.has(&id)? {
                return Err(Fail::new(CODE, format!("no object {} here", id.short())));
            }
            wants.push(id);
        } else if let Some(h) = line.strip_prefix("have ") {
            let id = ObjectId::from_hex(h)?;
            if store.has(&id)? {
                haves.push(id);
            }
        } else if line.is_empty() {
            break;
        }
    }
    let exclude = if haves.is_empty() {
        BTreeSet::new()
    } else {
        reachable_multi(&mut store, &haves)?
    };
    let plan = plan_transfer_multi(&mut store, &wants, &exclude)?;
    let mut out = BufWriter::with_capacity(1 << 16, std::io::stdout().lock());
    let bytes = write_pack(&store, &plan, &mut out)?;
    out.flush()?;
    info!(objects = plan.len(), bytes, "upload");
    Ok(())
}

/// With `git_dir`, the store mirrors that git repository (LosOS
/// Repos): under the mirror's lock the store first catches up with
/// git (a push git took a moment ago), then the workspaces move, then
/// git is brought in line, so neither side's push can undo the other's.
pub fn serve_receive(common: &Path, git_dir: Option<&Path>) -> Result<()> {
    let _lock = match git_dir {
        Some(g) => {
            let l = crate::mirror::lock(common)?;
            crate::mirror::import_locked(common, g)?;
            Some(l)
        }
        None => None,
    };
    let mut store = FsStore::new(common);
    let mut input = BufReader::with_capacity(1 << 16, std::io::stdin().lock());
    let mut updates: Vec<(String, Option<ObjectId>, ObjectId)> = Vec::new();
    loop {
        let mut line = String::new();
        if input.read_line(&mut line)? == 0 {
            break;
        }
        let line = line.trim_end_matches('\n');
        if line.is_empty() {
            break;
        }
        let parts: Vec<&str> = line.split(' ').collect();
        let ["update", ws, old, new] = parts[..] else {
            return Err(Fail::new(CODE, format!("not an update: {line}")));
        };
        if ws != "main" {
            crate::repo::valid_workspace_name(ws)?;
        }
        let old = if old == "-" {
            None
        } else {
            Some(ObjectId::from_hex(old)?)
        };
        updates.push((ws.to_string(), old, ObjectId::from_hex(new)?));
    }
    let (objects, bytes) = read_pack(&mut store, &mut input)?;
    let current = workspace_refs(common);
    let mut out = BufWriter::new(std::io::stdout().lock());
    for (ws, old, new) in updates {
        let now = current.get(&ws).copied();
        let verdict = if now != old {
            Err("the workspace moved on the server: pull first".to_string())
        } else if !store.has(&new)? {
            Err("the pushed snapshot did not arrive".to_string())
        } else if let Some(o) = now.filter(|o| *o != new) {
            match is_ancestor(&mut store, o, new) {
                Ok(true) => Ok(()),
                _ => Err("not a fast-forward: pull first".to_string()),
            }
        } else {
            Ok(())
        };
        match verdict {
            Ok(()) => {
                let dir = common.join("refs/workspaces");
                fs::create_dir_all(&dir)?;
                crate::repo::write_ref(&dir.join(&ws), new)?;
                writeln!(out, "ok {ws}")?;
            }
            Err(reason) => writeln!(out, "ng {ws} {reason}")?,
        }
    }
    if let Some(g) = git_dir {
        crate::mirror::export_locked(common, g)?;
    }
    out.flush()?;
    info!(objects, bytes, "receive");
    Ok(())
}

// ------------------------------------------------------------ client

struct Remote {
    url: String,
    /// `user:password` once the server asked and git credential gave one.
    auth: Option<(String, String)>,
}

fn scratch(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "speedrun-{}-{}-{name}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ))
}

/// Ask `git credential` (`fill`, `approve` or `reject`) about `url`.
fn credential(
    action: &str,
    url: &str,
    auth: Option<&(String, String)>,
) -> Option<(String, String)> {
    let mut input = format!("url={url}\n");
    if let Some((u, p)) = auth {
        input.push_str(&format!("username={u}\npassword={p}\n"));
    }
    input.push('\n');
    let mut child = Command::new("git")
        .args(["credential", action])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .ok()?;
    child.stdin.take()?.write_all(input.as_bytes()).ok()?;
    let out = child.wait_with_output().ok()?;
    if action != "fill" || !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut user = None;
    let mut pass = None;
    for line in text.lines() {
        if let Some(v) = line.strip_prefix("username=") {
            user = Some(v.to_string());
        } else if let Some(v) = line.strip_prefix("password=") {
            pass = Some(v.to_string());
        }
    }
    Some((user.unwrap_or_default(), pass?))
}

impl Remote {
    fn new(url: &str) -> Remote {
        let auth = std::env::var("SPEEDRUN_TOKEN")
            .ok()
            .filter(|t| !t.is_empty())
            .map(|t| ("speedrun".to_string(), t));
        Remote {
            url: url.trim_end_matches('/').to_string(),
            auth,
        }
    }

    /// One request with curl; the body from `body` (a file), the
    /// answer into `out`. A 401 asks git credential once and retries.
    fn call(&mut self, method: &str, path: &str, body: Option<&Path>, out: &Path) -> Result<()> {
        let url = format!("{}/speedrun/{path}", self.url);
        for attempt in 0..2 {
            let mut cmd = Command::new("curl");
            cmd.args(["-sS", "--globoff", "-X", method, "-o"])
                .arg(out)
                .args(["-w", "%{http_code}", "--config", "-"]);
            if let Some(b) = body {
                cmd.arg("--data-binary")
                    .arg(format!("@{}", b.display()))
                    .args(["-H", "Content-Type: application/x-speedrun"]);
            }
            cmd.arg(&url)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
            let mut child = cmd.spawn().map_err(|e| {
                Fail::new(CODE, format!("could not run curl: {e}")).help("curl must be on PATH")
            })?;
            {
                // Credentials on stdin, never on the command line.
                let mut stdin = child.stdin.take().expect("piped stdin");
                if let Some((u, p)) = &self.auth {
                    let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
                    writeln!(stdin, "user = \"{}:{}\"", esc(u), esc(p))?;
                }
            }
            let done = child.wait_with_output()?;
            let code: u16 = String::from_utf8_lossy(&done.stdout)
                .trim()
                .parse()
                .unwrap_or(0);
            if !done.status.success() || code == 0 {
                return Err(Fail::new(CODE, format!("{method} {url} failed"))
                    .help(String::from_utf8_lossy(&done.stderr).trim().to_string()));
            }
            if code == 401 && attempt == 0 {
                if let Some(a) = &self.auth {
                    credential("reject", &self.url, Some(a));
                }
                match credential("fill", &self.url, None) {
                    Some(a) => {
                        self.auth = Some(a);
                        continue;
                    }
                    None => break,
                }
            }
            if (200..300).contains(&code) {
                if attempt == 1 {
                    credential("approve", &self.url, self.auth.as_ref());
                }
                return Ok(());
            }
            let text = fs::read_to_string(out).unwrap_or_default();
            return Err(Fail::new(CODE, format!("{method} {url} answered {code}"))
                .help(text.trim().chars().take(400).collect::<String>()));
        }
        Err(
            Fail::new(CODE, format!("{} wants a sign-in", self.url)).help(
                "set SPEEDRUN_TOKEN, put user:token in the URL, or set up a git credential helper",
            ),
        )
    }

    fn refs(&mut self) -> Result<BTreeMap<String, ObjectId>> {
        let out = scratch("refs");
        let r = self.call("GET", "refs", None, &out);
        let text = fs::read_to_string(&out).unwrap_or_default();
        let _ = fs::remove_file(&out);
        r?;
        Ok(parse_refs(&text))
    }

    /// Fetch what `wants` reach and `haves` do not into `store`.
    fn fetch(
        &mut self,
        store: &mut FsStore,
        wants: &[ObjectId],
        haves: &[ObjectId],
    ) -> Result<(usize, u64)> {
        let body = scratch("want");
        let mut text = String::new();
        for w in wants {
            text.push_str(&format!("want {}\n", w.to_hex()));
        }
        for h in haves {
            text.push_str(&format!("have {}\n", h.to_hex()));
        }
        fs::write(&body, text)?;
        let out = scratch("pack");
        let r = self.call("POST", "upload", Some(&body), &out);
        let _ = fs::remove_file(&body);
        let result = r.and_then(|_| {
            let mut file = BufReader::with_capacity(1 << 16, fs::File::open(&out)?);
            read_pack(store, &mut file)
        });
        let _ = fs::remove_file(&out);
        result
    }
}

pub fn push(repo: &Repo, store: &mut FsStore, jobs: usize, url: &str) -> Result<()> {
    let snap = ensure_snapshot(repo, store, jobs)?;
    let Some(head) = snap.head else {
        return Err(Fail::new(
            "speedrun::nothing-to-push",
            "the current workspace has no snapshot yet (its worktree is empty)",
        ));
    };
    let mut remote = Remote::new(url);
    let refs = remote.refs()?;
    let old = refs.get(&repo.workspace).copied();
    if let Some(o) = old {
        if o == head {
            out!("{} is up to date at {}", repo.workspace, url);
            return Ok(());
        }
        if !(store.has(&o)? && is_ancestor(store, o, head)?) {
            return Err(Fail::new(
                "speedrun::non-fast-forward",
                format!(
                    "remote workspace '{}' has diverged from your snapshot",
                    repo.workspace
                ),
            )
            .help("run `speedrun sync pull <remote>` to merge first, then push again"));
        }
    }
    // Everything the server's heads reach that is here too is there
    // already: never sent again.
    let mut known = Vec::new();
    for id in refs.values() {
        if store.has(id)? {
            known.push(*id);
        }
    }
    let have = if known.is_empty() {
        BTreeSet::new()
    } else {
        reachable_multi(store, &known)?
    };
    let plan = plan_transfer(store, head, &have)?;
    let body = scratch("push");
    let bytes = {
        let mut w = BufWriter::with_capacity(1 << 16, fs::File::create(&body)?);
        writeln!(
            w,
            "update {} {} {}\n",
            repo.workspace,
            old.map(|o| o.to_hex()).unwrap_or_else(|| "-".into()),
            head.to_hex()
        )?;
        let n = write_pack(store, &plan, &mut w)?;
        w.flush()?;
        n
    };
    let out = scratch("answer");
    let r = remote.call("POST", "receive", Some(&body), &out);
    let _ = fs::remove_file(&body);
    let answer = fs::read_to_string(&out).unwrap_or_default();
    let _ = fs::remove_file(&out);
    r?;
    for line in answer.lines() {
        if let Some(reason) = line
            .strip_prefix("ng ")
            .and_then(|l| l.split_once(' '))
            .map(|(_, r)| r)
        {
            return Err(Fail::new("speedrun::push-refused", reason.to_string()));
        }
    }
    if !answer
        .lines()
        .any(|l| l.strip_prefix("ok ") == Some(repo.workspace.as_str()))
    {
        return Err(Fail::new(
            "speedrun::push-refused",
            format!("{url} did not take the push"),
        )
        .help(answer.trim().chars().take(400).collect::<String>()));
    }
    info!(workspace = %repo.workspace, objects = plan.len(), bytes, "push");
    out!(
        "pushed {} {} object(s), {} byte(s) to {}",
        repo.workspace,
        plan.len(),
        bytes,
        url
    );
    Ok(())
}

pub fn pull(repo: &Repo, store: &mut FsStore, jobs: usize, url: &str) -> Result<()> {
    let snap = ensure_snapshot(repo, store, jobs)?;
    let mut remote = Remote::new(url);
    let refs = remote.refs()?;
    let Some(remote_head) = refs.get(&repo.workspace).copied() else {
        return Err(Fail::new(
            "speedrun::no-remote-workspace",
            format!("remote has no workspace '{}'", repo.workspace),
        ));
    };
    if !store.has(&remote_head)? {
        let haves: Vec<ObjectId> = repo
            .workspace_names()?
            .iter()
            .filter_map(|n| repo.workspace_head(n).ok().flatten())
            .collect();
        let (count, bytes) = remote.fetch(store, &[remote_head], &haves)?;
        info!(workspace = %repo.workspace, objects = count, bytes, "fetch");
        out!("fetched {count} object(s), {bytes} byte(s)");
    }
    match merge_into(repo, store, &snap, remote_head, "the remote", jobs)? {
        MergeKind::AlreadyUpToDate => out!("already up to date"),
        MergeKind::FastForward => out!("fast-forward to {}", remote_head.short()),
        MergeKind::Merged(id) => out!("merged as {}", id.short()),
    }
    Ok(())
}

pub fn clone(url: &str, dst: &Path, jobs: usize) -> Result<()> {
    if dst.exists()
        && fs::read_dir(dst)
            .map(|mut d| d.next().is_some())
            .unwrap_or(false)
    {
        return Err(Fail::new(
            "speedrun::destination-exists",
            format!("destination {} is not empty", dst.display()),
        ));
    }
    let mut remote = Remote::new(url);
    let refs = remote.refs()?;
    fs::create_dir_all(dst)?;
    let common = dst.join(".speedrun");
    init_common(&common)?;
    let mut local = FsStore::new_known_empty(&common);
    let wants: Vec<ObjectId> = refs.values().copied().collect();
    let (count, bytes) = if wants.is_empty() {
        (0, 0)
    } else {
        remote.fetch(&mut local, &wants, &[])?
    };
    let heads: Vec<(String, ObjectId)> = refs.into_iter().collect();
    for (name, head) in &heads {
        crate::repo::write_ref(&common.join("refs/workspaces").join(name), *head)?;
    }
    let mut local = FsStore::new(&common);
    crate::sync::materialize(dst, &mut local, &heads, jobs)?;
    info!(objects = count, bytes, "clone");
    out!(
        "cloned {} object(s), {} byte(s), {} workspace(s) into {}",
        count,
        bytes,
        heads.len(),
        dst.display()
    );
    Ok(())
}
