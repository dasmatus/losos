//! Git backward compatibility through git's own fast-import/export
//! stream format, plus branch↔workspace name mapping.
//!
//! speedrun's store is its own (BLAKE3 ids, chunked blobs); git's is
//! SHA-1 packs. Translating between the two object models directly
//! would mean reimplementing pack delta chains, so import/export go
//! through the stream format git itself defines for exactly this —
//! `git fast-export` in, `git fast-import` out. History (parents,
//! messages, authors, times, file modes) survives; hashes do not,
//! and do not need to.
//!
//! Mapping: a git branch becomes a workspace, and the workspace you
//! are standing in becomes the branch git had checked out — that is
//! what makes a round trip land where it started. The mapping is
//! persisted in `.speedrun/git-map` (`branch<TAB>workspace`) because
//! branch names may contain `/`, which workspace names may not.
//! `sync push-git` exports to a throwaway bare repo and pushes it
//! with git, which is the bridge to LosOS Repos: a push there is what
//! Mesh CI runs on.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use speedrun_core::gitstream::{quote_path, ExportItem, GitChange};
use speedrun_core::object::Object;
use speedrun_core::store::{blob_bytes, blob_from_data, Store};
use speedrun_core::tree::{changed_paths, flatten_root, ChangeKind};

use crate::error::{Fail, Result};
use crate::repo::{
    checkout_tree, checkout_tree_ex, commit_of, ensure_snapshot, reflink_registry, tree_of_commit,
    FsStore, Repo,
};

fn git_missing(e: std::io::Error) -> Fail {
    if e.kind() == std::io::ErrorKind::NotFound {
        Fail::new("speedrun::git-not-found", "git is not on PATH").help(
            "git is only needed for import-git/export-git/push-git; every other speedrun command works without it",
        )
    } else {
        Fail::from(e)
    }
}

fn git_output(git_path: &Path, args: &[&str]) -> Result<Vec<u8>> {
    let out = Command::new("git")
        .arg("-C")
        .arg(git_path)
        .args(args)
        .output()
        .map_err(git_missing)?;
    if out.status.success() {
        Ok(out.stdout)
    } else {
        Err(Fail::new(
            "speedrun::git",
            format!("git {} failed", args.first().copied().unwrap_or("?")),
        )
        .help(String::from_utf8_lossy(&out.stderr).trim().to_string()))
    }
}

fn load_map(repo: &Repo) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    if let Ok(text) = fs::read_to_string(repo.common.join("git-map")) {
        for line in text.lines() {
            if let Some((b, w)) = line.split_once('\t') {
                out.insert(b.trim().to_string(), w.trim().to_string());
            }
        }
    }
    out
}

fn save_map(repo: &Repo, map: &BTreeMap<String, String>) -> Result<()> {
    let mut text = String::new();
    for (b, w) in map {
        text.push_str(&format!("{b}\t{w}\n"));
    }
    let path = repo.common.join("git-map");
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, text)?;
    fs::rename(&tmp, &path)?;
    Ok(())
}

/// The branch the `main` workspace exports as: the branch it was
/// imported from, else `main`.
fn main_branch(repo: &Repo) -> String {
    load_map(repo)
        .into_iter()
        .find(|(_, ws)| ws == "main")
        .map(|(branch, _)| branch)
        .unwrap_or_else(|| "main".to_string())
}

/// Point an unborn HEAD at `branch` once it exists. `git init --bare`
/// leaves HEAD on `refs/heads/master` (or init.defaultBranch), which
/// no export writes, so a clone of a fresh export checked nothing out.
/// A HEAD that already names a commit is the far side's choice and
/// stays.
fn adopt_head(git_dir: &Path, branch: &str) -> Result<()> {
    if git_output(git_dir, &["rev-parse", "-q", "--verify", "HEAD"]).is_ok() {
        return Ok(());
    }
    let reference = format!("refs/heads/{branch}");
    if git_output(git_dir, &["rev-parse", "-q", "--verify", &reference]).is_err() {
        return Ok(());
    }
    git_output(git_dir, &["symbolic-ref", "HEAD", &reference]).map(|_| ())
}

pub(crate) fn sanitize_workspace(branch: &str, used: &mut BTreeSet<String>) -> String {
    let mut base: String = branch
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') {
                c
            } else {
                '-'
            }
        })
        .collect();
    while base.starts_with('.') || base.ends_with('.') {
        base = base.trim_matches('.').to_string();
    }
    if base.is_empty() {
        base = "imported".to_string();
    }
    let mut candidate = base.clone();
    let mut n = 2;
    while used.contains(&candidate) {
        candidate = format!("{base}-{n}");
        n += 1;
    }
    used.insert(candidate.clone());
    candidate
}

fn short_ref(reference: &str) -> Option<String> {
    reference
        .strip_prefix("refs/heads/")
        .map(ToString::to_string)
}

pub fn import_git(repo: &Repo, store: &mut FsStore, jobs: usize, git_path: &Path) -> Result<()> {
    if !repo.is_main {
        return Err(Fail::new(
            "speedrun::import-git",
            "import-git runs at the repository root (the main workspace)",
        ));
    }
    let snap = ensure_snapshot(repo, store, jobs)?;
    let prior_files = snap.files.clone();

    let listed = git_output(
        git_path,
        &["for-each-ref", "--format=%(refname:short)", "refs/heads"],
    )?;
    let branches: Vec<String> = String::from_utf8_lossy(&listed)
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();
    if branches.is_empty() {
        return Err(Fail::new(
            "speedrun::import-git",
            format!("{} has no branches", git_path.display()),
        ));
    }
    let head_branch = git_output(git_path, &["symbolic-ref", "-q", "--short", "HEAD"])
        .ok()
        .and_then(|b| String::from_utf8(b).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let mut args: Vec<&str> = vec!["fast-export"];
    for b in &branches {
        args.push(b.as_str());
    }
    // Streaming pipeline: a producer thread runs fast-export and
    // parses items off its stdout pipe into a bounded channel
    // (8 items in flight); this thread applies them to the store
    // as they arrive and drops each blob payload after storing
    // it. Peak memory is the largest blob plus the channel
    // window, not the whole stream (buffering everything peaked
    // at 4.2 GiB RSS on this repo's main-only stream).
    let mut child = Command::new("git")
        .arg("-C")
        .arg(git_path)
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(git_missing)?;
    let child_stdout = child
        .stdout
        .take()
        .ok_or_else(|| Fail::new("speedrun::import-git", "git fast-export gave no stdout"))?;
    let child_stderr = child.stderr.take();
    let stderr_thread = std::thread::spawn(move || {
        let mut text = String::new();
        if let Some(mut pipe) = child_stderr {
            use std::io::Read as _;
            let _ = pipe.by_ref().take(65_536).read_to_string(&mut text);
        }
        text
    });
    let (tx, rx) = std::sync::mpsc::sync_channel::<
        std::result::Result<speedrun_core::gitstream::ExportItem, String>,
    >(8);
    let producer = std::thread::spawn(move || {
        use std::io::BufRead as _;
        let mut reader = std::io::BufReader::with_capacity(64 * 1024, child_stdout);
        let mut parser = speedrun_core::gitstream::StreamParser::new();
        let mut send_err: Option<String> = None;
        'outer: loop {
            loop {
                match parser.next_item() {
                    Ok(Some(item)) => {
                        if tx.send(Ok(item)).is_err() {
                            break 'outer;
                        }
                    }
                    Ok(None) => break,
                    Err(e) => {
                        send_err = Some(e.to_string());
                        break 'outer;
                    }
                }
            }
            let buf = match reader.fill_buf() {
                Ok(b) => b,
                Err(e) => {
                    send_err = Some(e.to_string());
                    break;
                }
            };
            if buf.is_empty() {
                parser.finish();
                loop {
                    match parser.next_item() {
                        Ok(Some(item)) => {
                            if tx.send(Ok(item)).is_err() {
                                break 'outer;
                            }
                        }
                        Ok(None) => break 'outer,
                        Err(e) => {
                            send_err = Some(e.to_string());
                            break 'outer;
                        }
                    }
                }
            }
            let n = buf.len();
            parser.push_data(buf);
            reader.consume(n);
        }
        if let Some(e) = send_err {
            let _ = tx.send(Err(e));
        }
    });

    let mut blob_marks: HashMap<u64, speedrun_core::ObjectId> = HashMap::new();
    let mut commit_marks: HashMap<u64, speedrun_core::ObjectId> = HashMap::new();
    // Tree ids by mark, instead of a retained full FileMap per
    // commit: each commit applies its fast-export delta to its
    // parent tree's spine (apply_changes), so import is
    // O(changes x depth) per commit, not O(commits x files).
    let mut tree_marks: HashMap<u64, speedrun_core::ObjectId> = HashMap::new();
    let empty_tree = {
        let e = Object::Tree(Vec::new());
        let id = e.id();
        store.put_known(id, &e)?;
        id
    };
    let mut branch_tree: BTreeMap<String, speedrun_core::ObjectId> = BTreeMap::new();
    let mut branch_head: BTreeMap<String, speedrun_core::ObjectId> = BTreeMap::new();
    let mut commit_count = 0usize;

    for received in &rx {
        let item = received.map_err(|e| Fail::new("speedrun::import-git", e))?;
        match item {
            ExportItem::Blob { mark, data } => {
                let id = blob_from_data(store, &data)?;
                blob_marks.insert(mark, id);
            }
            ExportItem::Reset { reference, from } => {
                let Some(branch) = short_ref(&reference) else {
                    continue;
                };
                let tree = from
                    .and_then(|m| tree_marks.get(&m).copied())
                    .unwrap_or(empty_tree);
                if let Some(m) = from {
                    if let Some(id) = commit_marks.get(&m) {
                        branch_head.insert(branch.clone(), *id);
                    }
                }
                branch_tree.insert(branch, tree);
            }
            ExportItem::Commit {
                reference,
                mark,
                author,
                message,
                from,
                merges,
                changes,
                delete_all,
            } => {
                let Some(branch) = short_ref(&reference) else {
                    continue;
                };
                commit_count += 1;
                let base_tree = if delete_all {
                    empty_tree
                } else if let Some(f) = from {
                    tree_marks.get(&f).copied().unwrap_or(empty_tree)
                } else {
                    branch_tree.get(&branch).copied().unwrap_or(empty_tree)
                };
                // Coalesce to last-op-per-path, then drop ops
                // shadowed by a later ancestor/descendant op (the
                // sequential FileMap application this replaces let
                // the later op win wholesale).
                let mut by_path: BTreeMap<String, (usize, Option<(u32, speedrun_core::ObjectId)>)> =
                    BTreeMap::new();
                for (idx, change) in changes.iter().enumerate() {
                    match change {
                        GitChange::Modify {
                            mode,
                            blob_mark,
                            path,
                        } => {
                            let blob = blob_marks.get(blob_mark).copied().ok_or_else(|| {
                                Fail::new(
                                    "speedrun::import-git",
                                    format!("commit references unknown blob mark :{blob_mark}"),
                                )
                            })?;
                            by_path.insert(path.clone(), (idx, Some((*mode, blob))));
                        }
                        GitChange::Gitlink { sha, path } => {
                            by_path.insert(
                                path.clone(),
                                (
                                    idx,
                                    Some((
                                        speedrun_core::object::MODE_GITLINK,
                                        speedrun_core::ObjectId::gitlink_id(sha),
                                    )),
                                ),
                            );
                        }
                        GitChange::Inline { mode, path, data } => {
                            let blob = blob_from_data(store, data)?;
                            by_path.insert(path.clone(), (idx, Some((*mode, blob))));
                        }
                        GitChange::Delete { path } => {
                            by_path.insert(path.clone(), (idx, None));
                        }
                    }
                }
                let is_ancestor =
                    |a: &str, b: &str| b.strip_prefix(a).is_some_and(|r| r.starts_with('/'));
                type Op = (String, Option<(u32, speedrun_core::ObjectId)>);
                let ops: Vec<Op> = by_path
                    .iter()
                    .filter(|(path, (idx, _))| {
                        !by_path.iter().any(|(other, (oidx, _))| {
                            *oidx > *idx && (is_ancestor(other, path) || is_ancestor(path, other))
                        })
                    })
                    .map(|(path, (_, op))| (path.clone(), *op))
                    .collect();
                let tree = speedrun_core::tree::apply_changes(store, Some(base_tree), &ops)?;
                let mut parents: Vec<speedrun_core::ObjectId> = Vec::new();
                if let Some(f) = from {
                    if let Some(id) = commit_marks.get(&f) {
                        parents.push(*id);
                    }
                }
                for m in merges {
                    if let Some(id) = commit_marks.get(&m) {
                        if !parents.contains(id) {
                            parents.push(*id);
                        }
                    }
                }
                let (ident, time) = match author {
                    Some(i) => (i.name_email.clone(), i.time),
                    None => (repo.author(), crate::repo::now_secs()),
                };
                let commit = speedrun_core::object::Commit {
                    tree,
                    parents,
                    message: String::from_utf8_lossy(&message).into_owned(),
                    author: ident,
                    time,
                    git: None,
                };
                let id = store.put(&Object::Commit(commit))?;
                if let Some(m) = mark {
                    commit_marks.insert(m, id);
                    tree_marks.insert(m, tree);
                }
                branch_tree.insert(branch.clone(), tree);
                branch_head.insert(branch, id);
            }
        }
    }

    let _ = producer.join();
    let status = child.wait().map_err(Fail::from)?;
    let git_stderr = stderr_thread.join().unwrap_or_default();
    if !status.success() {
        return Err(Fail::new("speedrun::import-git", "git fast-export failed")
            .help(git_stderr.trim().to_string()));
    }

    // The branch git had checked out becomes the main workspace;
    // that is what makes the round trip land where it started.
    let main_branch = [
        head_branch.clone(),
        Some("main".to_string()),
        Some("master".to_string()),
    ]
    .into_iter()
    .flatten()
    .find(|b| branch_head.contains_key(b))
    .or_else(|| branch_head.keys().next().cloned());

    let mut map = load_map(repo);
    let mut used: BTreeSet<String> = repo.workspace_names()?;
    for w in map.values() {
        used.insert(w.clone());
    }
    let prior_heads: BTreeMap<String, Option<speedrun_core::ObjectId>> = used
        .iter()
        .map(|w| (w.clone(), repo.workspace_head(w).ok().flatten()))
        .collect();

    for (branch, id) in &branch_head {
        let ws = if Some(branch) == main_branch.as_ref() {
            map.insert(branch.clone(), "main".to_string());
            "main".to_string()
        } else if let Some(existing) = map.get(branch).cloned() {
            existing
        } else {
            let ws = sanitize_workspace(branch, &mut used);
            map.insert(branch.clone(), ws.clone());
            ws
        };
        repo.set_workspace_head(&ws, *id)?;
    }
    save_map(repo, &map)?;

    // Pass 1: the current workspace (the branch git had checked
    // out, mapped to it): its files become the reflink sources.
    let mut reflink: BTreeMap<speedrun_core::ObjectId, PathBuf> = BTreeMap::new();
    for (branch, id) in &branch_head {
        let ws = map.get(branch).cloned().unwrap_or_else(|| branch.clone());
        if ws == repo.workspace {
            let tree = tree_of_commit(store, *id)?;
            checkout_tree(repo, store, tree, Some(&prior_files), jobs)?;
            reflink = reflink_registry(store, &repo.root, tree)?;
        }
    }
    // Pass 2: every other workspace, reflinking identical blobs
    // from pass 1 instead of reassembling their chunks again.
    for (branch, id) in &branch_head {
        let ws = map.get(branch).cloned().unwrap_or_else(|| branch.clone());
        let tree = tree_of_commit(store, *id)?;
        if ws != repo.workspace {
            let root = repo.worktree_root(&ws);
            if !root.exists() {
                fs::create_dir_all(&root)?;
                let pointer = format!("speedrun-dir: {}\nworkspace: {ws}\n", repo.common.display());
                fs::write(root.join(".speedrun"), pointer)?;
            }
            let view = Repo {
                root: root.clone(),
                main_root: repo.main_root.clone(),
                common: repo.common.clone(),
                workspace: ws.clone(),
                is_main: false,
            };
            let previous = match prior_heads.get(&ws).copied().flatten() {
                Some(old) => {
                    let old_tree = tree_of_commit(store, old)?;
                    Some(flatten_root(store, &old_tree)?)
                }
                None => None,
            };
            checkout_tree_ex(
                &view,
                store,
                tree,
                previous.as_ref(),
                true,
                jobs,
                Some(&reflink),
            )?;
        }
    }

    tracing::info!(
        branches = branch_head.len(),
        commits = commit_count,
        "import-git"
    );
    out!(
        "imported {} branch(es), {} commit(s) from {}",
        branch_head.len(),
        commit_count,
        git_path.display()
    );
    Ok(())
}

pub(crate) fn format_ident(author: &str, time: i64) -> String {
    let (name, email) = match (author.find('<'), author.find('>')) {
        (Some(a), Some(b)) if a < b => (
            author[..a].trim().to_string(),
            author[a + 1..b].trim().to_string(),
        ),
        _ => (author.trim().to_string(), String::new()),
    };
    let name = if name.is_empty() {
        "speedrun".to_string()
    } else {
        name
    };
    format!("{name} <{email}> {time} +0000")
}

/// One cached pass over every workspace head: each distinct
/// commit is read once, claimed by the first workspace (sorted
/// order) whose history reaches it, and emitted parents-first from
/// the cache. The old shape re-walked the whole history per
/// workspace for ownership, then re-read every commit (and parent)
/// again during emission.
type NamedHeads = Vec<(String, speedrun_core::ObjectId)>;
type TopoCache = (
    Vec<speedrun_core::ObjectId>,
    std::collections::BTreeMap<speedrun_core::ObjectId, speedrun_core::object::Commit>,
    std::collections::BTreeMap<speedrun_core::ObjectId, String>,
);
type ExportOutcome = (usize, usize, NamedHeads);

fn topo_cached(store: &mut FsStore, named_heads: &NamedHeads) -> Result<TopoCache> {
    let mut commits: std::collections::BTreeMap<_, speedrun_core::object::Commit> =
        std::collections::BTreeMap::new();
    let mut owner: std::collections::BTreeMap<speedrun_core::ObjectId, String> =
        std::collections::BTreeMap::new();
    for (name, head) in named_heads {
        let mut stack = vec![*head];
        while let Some(id) = stack.pop() {
            if owner.contains_key(&id) {
                continue;
            }
            let c = commit_of(store, id)?;
            for par in c.parents.iter().rev() {
                stack.push(*par);
            }
            owner.insert(id, name.clone());
            commits.insert(id, c);
        }
    }
    let mut seen: BTreeSet<speedrun_core::ObjectId> = BTreeSet::new();
    let mut order = Vec::new();
    let mut stack: Vec<(speedrun_core::ObjectId, bool)> =
        named_heads.iter().map(|(_, h)| (*h, false)).collect();
    while let Some((id, expanded)) = stack.pop() {
        if expanded {
            if seen.insert(id) {
                order.push(id);
            }
            continue;
        }
        if seen.contains(&id) {
            continue;
        }
        stack.push((id, true));
        if let Some(c) = commits.get(&id) {
            for par in c.parents.iter().rev() {
                stack.push((*par, false));
            }
        }
    }
    Ok((order, commits, owner))
}

fn export_stream(
    repo: &Repo,
    store: &mut FsStore,
    writer: &mut impl Write,
) -> Result<ExportOutcome> {
    let map = load_map(repo);
    let mut rev: HashMap<String, String> = HashMap::new();
    for (branch, ws) in &map {
        rev.entry(ws.clone()).or_insert_with(|| branch.clone());
    }
    let mut named_heads: Vec<(String, speedrun_core::ObjectId)> = Vec::new();
    for name in repo.workspace_names()? {
        if let Some(head) = repo.workspace_head(&name)? {
            named_heads.push((name, head));
        }
    }
    let workspaces = named_heads.len();
    let (order, commits, owner) = topo_cached(store, &named_heads)?;
    let mut next_mark = 1u64;
    let mut blob_marks: HashMap<speedrun_core::ObjectId, u64> = HashMap::new();
    let mut commit_marks: HashMap<speedrun_core::ObjectId, u64> = HashMap::new();
    let mut exported = 0usize;

    let write_blob = |writer: &mut dyn Write,
                      store: &mut FsStore,
                      mark: u64,
                      blob: speedrun_core::ObjectId|
     -> Result<()> {
        let data = blob_bytes(store, &blob)?;
        writeln!(writer, "blob").map_err(Fail::from)?;
        writeln!(writer, "mark :{mark}").map_err(Fail::from)?;
        writeln!(writer, "data {}", data.len()).map_err(Fail::from)?;
        writer.write_all(&data).map_err(Fail::from)?;
        writeln!(writer).map_err(Fail::from)?;
        Ok(())
    };

    for id in &order {
        let Some(c) = commits.get(id) else {
            continue;
        };
        let branch = match owner.get(id) {
            Some(ws) => rev.get(ws).cloned().unwrap_or_else(|| ws.clone()),
            None => "main".to_string(),
        };
        let parent_tree = c
            .parents
            .first()
            .and_then(|p| commits.get(p))
            .map(|p| p.tree);
        let changes = changed_paths(store, parent_tree, Some(c.tree))?;
        for change in &changes {
            if change.new_mode == Some(speedrun_core::object::MODE_GITLINK) {
                continue;
            }
            if let Some(blob) = change.new {
                if let std::collections::hash_map::Entry::Vacant(v) = blob_marks.entry(blob) {
                    let m = next_mark;
                    next_mark += 1;
                    v.insert(m);
                    write_blob(writer, store, m, blob)?;
                }
            }
        }
        let mark = next_mark;
        next_mark += 1;
        let ident = format_ident(&c.author, c.time);
        writeln!(writer, "commit refs/heads/{branch}").map_err(Fail::from)?;
        writeln!(writer, "mark :{mark}").map_err(Fail::from)?;
        writeln!(writer, "author {ident}").map_err(Fail::from)?;
        writeln!(writer, "committer {ident}").map_err(Fail::from)?;
        writeln!(writer, "data {}", c.message.len()).map_err(Fail::from)?;
        writer.write_all(c.message.as_bytes()).map_err(Fail::from)?;
        writeln!(writer).map_err(Fail::from)?;
        match c.parents.first().and_then(|p| commit_marks.get(p)) {
            Some(p) => writeln!(writer, "from :{p}").map_err(Fail::from)?,
            None => writeln!(writer, "deleteall").map_err(Fail::from)?,
        };
        for extra in c.parents.iter().skip(1) {
            if let Some(m) = commit_marks.get(extra) {
                writeln!(writer, "merge :{m}").map_err(Fail::from)?;
            }
        }
        for change in &changes {
            match change.kind {
                ChangeKind::Deleted => {
                    writeln!(writer, "D {}", quote_path(&change.path)).map_err(Fail::from)?;
                }
                _ => {
                    let mode = change.new_mode.unwrap_or(0o100644);
                    let Some(blob) = change.new else { continue };
                    if mode == speedrun_core::object::MODE_GITLINK {
                        let Some(sha) = blob.as_gitlink() else {
                            continue;
                        };
                        let hex = speedrun_core::ObjectId::gitlink_id(&sha).to_hex();
                        writeln!(
                            writer,
                            "M {:o} {} {}",
                            mode,
                            &hex[..40],
                            quote_path(&change.path)
                        )
                        .map_err(Fail::from)?;
                        continue;
                    }
                    let Some(m) = blob_marks.get(&blob).copied() else {
                        continue;
                    };
                    writeln!(writer, "M {:o} :{m} {}", mode, quote_path(&change.path))
                        .map_err(Fail::from)?;
                }
            }
        }
        writeln!(writer).map_err(Fail::from)?;
        commit_marks.insert(*id, mark);
        exported += 1;
    }
    // A commit shared by several workspaces was emitted onto one
    // branch; reset every branch to its own workspace head so each
    // tip is exact.
    for (name, head) in &named_heads {
        if let Some(m) = commit_marks.get(head) {
            let branch = rev.get(name).cloned().unwrap_or_else(|| name.clone());
            writeln!(writer, "reset refs/heads/{branch}").map_err(Fail::from)?;
            writeln!(writer, "from :{m}").map_err(Fail::from)?;
            writeln!(writer).map_err(Fail::from)?;
        }
    }
    Ok((workspaces, exported, named_heads))
}

pub fn export_git(repo: &Repo, store: &mut FsStore, jobs: usize, target: &Path) -> Result<()> {
    export_git_inner(repo, store, jobs, target, false).map(|_| ())
}

fn export_git_inner(
    repo: &Repo,
    store: &mut FsStore,
    jobs: usize,
    target: &Path,
    quiet: bool,
) -> Result<ExportOutcome> {
    ensure_snapshot(repo, store, jobs)?;
    if !target.exists() {
        let out = Command::new("git")
            .args(["init", "--bare", "-q"])
            .arg(target)
            .output()
            .map_err(git_missing)?;
        if !out.status.success() {
            return Err(Fail::new(
                "speedrun::export-git",
                format!("git init --bare {} failed", target.display()),
            )
            .help(String::from_utf8_lossy(&out.stderr).trim().to_string()));
        }
    } else if git_output(target, &["rev-parse", "--git-dir"]).is_err() {
        return Err(Fail::new(
            "speedrun::export-git",
            format!("{} is not a git repository", target.display()),
        ));
    }
    let mut child: Child = Command::new("git")
        .arg("-C")
        .arg(target)
        .args(["fast-import", "--quiet"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(git_missing)?;
    let streamed = {
        let Some(stdin) = child.stdin.take() else {
            return Err(Fail::new(
                "speedrun::export-git",
                "git fast-import gave no stdin",
            ));
        };
        // fast-import reads a stream; unbuffered writeln! per line
        // is a syscall per commit line. Buffer generously and flush
        // by dropping into the child.
        let mut buffered = std::io::BufWriter::with_capacity(8 * 1024, stdin);
        let result = export_stream(repo, store, &mut buffered);
        let flushed = buffered.flush().map_err(Fail::from);
        drop(buffered);
        match (result, flushed) {
            (Ok(v), Ok(())) => Ok(v),
            (Err(e), _) => Err(e),
            (Ok(_), Err(e)) => Err(e),
        }
    };
    let out = child.wait_with_output().map_err(Fail::from)?;
    // Git's own rejection explains a broken pipe better than the
    // pipe error does: surface it first when the child failed.
    if !out.status.success() {
        return Err(Fail::new("speedrun::export-git", "git fast-import failed")
            .help(String::from_utf8_lossy(&out.stderr).trim().to_string()));
    }
    let (workspaces, commits, heads) = streamed?;
    adopt_head(target, &main_branch(repo))?;
    if !quiet {
        out!(
            "exported {workspaces} workspace(s), {commits} commit(s) to git repository {}",
            target.display()
        );
    }
    Ok((workspaces, commits, heads))
}

pub fn push_git(repo: &Repo, store: &mut FsStore, jobs: usize, target_arg: &str) -> Result<()> {
    let target = repo.resolve_target(target_arg);
    let unique = format!(
        "speedrun-push-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    );
    let tmp: PathBuf = std::env::temp_dir().join(unique);
    fs::create_dir_all(&tmp)?;
    let bare = tmp.join("repo.git");
    // A local path target that does not exist yet becomes a fresh
    // bare repo, mirroring `sync push`; URLs (LosOS Repos, ssh) are
    // assumed to exist on the far side.
    let local_target = !target.contains("://") && !target.contains('@');
    if local_target && !Path::new(&target).exists() {
        let out = Command::new("git")
            .args(["init", "--bare", "-q"])
            .arg(&target)
            .output()
            .map_err(git_missing)?;
        if !out.status.success() {
            return Err(Fail::new(
                "speedrun::push-git",
                format!("git init --bare {target} failed"),
            )
            .help(String::from_utf8_lossy(&out.stderr).trim().to_string()));
        }
    }
    let result = export_git_inner(repo, store, jobs, &bare, true).and_then(|(_w, _c, heads)| {
        let map = load_map(repo);
        let mut rev: HashMap<String, String> = HashMap::new();
        for (branch, ws) in &map {
            rev.entry(ws.clone()).or_insert_with(|| branch.clone());
        }
        let mut refspecs: Vec<String> = Vec::new();
        for (name, _) in &heads {
            let branch = rev.get(name).cloned().unwrap_or_else(|| name.clone());
            refspecs.push(format!("refs/heads/{branch}:refs/heads/{branch}"));
        }
        let mut cmd = Command::new("git");
        cmd.arg("-C").arg(&bare).arg("push").arg("-q").arg(&target);
        for r in &refspecs {
            cmd.arg(r);
        }
        let out = cmd.output().map_err(git_missing)?;
        if out.status.success() {
            if local_target {
                adopt_head(Path::new(&target), &main_branch(repo))?;
            }
            Ok(())
        } else {
            Err(
                Fail::new("speedrun::push-git", format!("git push to {target} failed"))
                    .help(String::from_utf8_lossy(&out.stderr).trim().to_string()),
            )
        }
    });
    let _ = fs::remove_dir_all(&tmp);
    result?;
    out!("pushed to {target}");
    Ok(())
}
