//! speedrun: a faster VCS built on chunked content addressing.
//!
//! No branches, no staging area, no `commit`: a repository has
//! workspaces (linked worktrees over one shared store) and entering
//! a workspace and running any command auto-commits a snapshot of
//! whatever changed. Sync transfers only the chunks the far side
//! lacks. `check` runs only the suites the changed files need.

mod cache;
mod checkrun;
mod error;
mod git;
mod repo;
mod sync;

use std::collections::BTreeSet;
use std::path::PathBuf;

use clap::{Parser, Subcommand};
use speedrun_core::diff::{diff_text, is_binary, LineDiff};
use speedrun_core::object::Object;
use speedrun_core::store::{blob_bytes, Store};
use tracing::info;
use tracing_subscriber::EnvFilter;

use error::{Fail, Result};
use repo::{
    change_word, checkout_tree, commit_of, ensure_snapshot, format_time, init_at, merge_into,
    snapshot_changes, tree_of_commit, valid_workspace_name, FsStore, MergeKind, Repo,
};

#[derive(Parser)]
#[command(
    name = "speedrun",
    version,
    about = "A faster VCS: chunked sync, workspace auto-commits, relevant-only checks",
    long_about = "Workspaces are linked worktrees over one shared object store. \
                  Edits auto-commit as snapshots on the next run. Sync sends \
                  only chunks the far side lacks."
)]
struct Cli {
    /// Worker threads for hashing and checks (0 = auto, up to 8).
    #[arg(short = 'j', long = "jobs", global = true, default_value_t = 0)]
    jobs: usize,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Initialise a repository here (or at PATH).
    Init {
        #[arg(default_value = ".")]
        path: PathBuf,
    },
    /// Clone a bare speedrun directory (or repo root) into PATH.
    Clone { src: PathBuf, dst: Option<PathBuf> },
    /// Auto-snapshot pending edits and report the change set.
    Status,
    /// Show the latest snapshot's changes vs its parent.
    Diff,
    /// Force the auto-snapshot now (every other command does it too).
    Snapshot,
    /// Snapshot history of the current workspace.
    Log {
        #[arg(short = 'n', long = "limit", default_value_t = 20)]
        limit: usize,
    },
    /// Workspaces: linked worktrees with their own auto-commits.
    Workspace {
        #[command(subcommand)]
        cmd: WorkspaceCmd,
    },
    /// Merge another workspace's snapshot into this one.
    Merge { workspace: String },
    /// Restore an earlier snapshot as a new snapshot (history is
    /// append-only; nothing is rewritten).
    Restore { snapshot: String },
    /// Push or pull the current workspace against a bare remote.
    Sync {
        #[command(subcommand)]
        cmd: SyncCmd,
    },
    /// Import a git repository: branches become workspaces, the
    /// checked-out branch becomes main. Needs git on PATH.
    ImportGit { repo: PathBuf },
    /// Export every workspace to a git repository (created bare if
    /// PATH does not exist): workspaces become branches.
    ExportGit { target: PathBuf },
    /// Named sync targets (mesh paths, LosOS Repos URLs).
    Remote {
        #[command(subcommand)]
        cmd: RemoteCmd,
    },
    /// Run the test/lint jobs relevant to the changed files.
    Check {
        /// Check every file, not only the latest snapshot's changes.
        #[arg(long)]
        all: bool,
        /// Ignore the green-result cache.
        #[arg(long)]
        force: bool,
    },
    /// The artifact cache: put/get/list/stats/prune, keyed content.
    Cache {
        #[command(subcommand)]
        cmd: CacheCmd,
    },
    /// Verify every stored object hashes to its name and every
    /// workspace head is fully reachable.
    Verify,
    /// Delete objects no workspace snapshot reaches.
    Gc,
}

#[derive(Subcommand)]
enum CacheCmd {
    /// Hash files (or stdin) into a cache key.
    Key { files: Vec<PathBuf> },
    /// Store paths under NAME for KEY material.
    Put {
        name: String,
        #[arg(long)]
        key: String,
        paths: Vec<PathBuf>,
    },
    /// Restore an artifact into DEST (empty dir recommended).
    Get {
        name: String,
        #[arg(long)]
        key: Option<String>,
        /// Restore the most recently stored entry for NAME.
        #[arg(long)]
        latest: bool,
        dest: PathBuf,
    },
    /// List cached artifacts.
    List,
    /// Sizes: object store, check cache, cargo target cache.
    Stats,
    /// Drop check-cache entries and cargo target dirs older than N days.
    Prune {
        #[arg(long, default_value_t = 30)]
        max_age_days: u64,
    },
}

#[derive(Subcommand)]
enum WorkspaceCmd {
    /// List workspaces, snapshots, and worktree paths.
    List,
    /// Create a linked worktree at .workspaces/<name>/, starting
    /// from the current snapshot.
    New { name: String },
    /// Print a workspace's worktree path (for `cd "$(…)"`).
    Switch { name: String },
    /// Remove a linked workspace and its ref.
    Remove {
        name: String,
        #[arg(long)]
        force: bool,
    },
}

#[derive(Subcommand)]
enum RemoteCmd {
    /// Add or replace a named target.
    Add { name: String, target: String },
    /// List named targets.
    List,
    /// Remove a named target.
    Remove { name: String },
}

#[derive(Subcommand)]
enum SyncCmd {
    Push {
        remote: String,
    },
    Pull {
        remote: String,
    },
    /// Export to git and push with git (e.g. to LosOS Repos, which
    /// is what Mesh CI runs on). Target may be a remote name.
    PushGit {
        remote: String,
    },
}

fn resolve_jobs(explicit: usize) -> usize {
    if explicit > 0 {
        explicit
    } else {
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1)
            .clamp(1, 8)
    }
}

fn open() -> Result<(Repo, FsStore)> {
    let repo = Repo::discover(&std::env::current_dir()?)?;
    let store = repo.store();
    Ok((repo, store))
}

fn cmd_status(jobs: usize) -> Result<()> {
    let (repo, mut store) = open()?;
    let snap = ensure_snapshot(&repo, &mut store, jobs)?;
    let head = snap.head.map(|h| h.short()).unwrap_or_else(|| "-".into());
    if snap.created {
        println!("workspace '{}': auto-snapshot {}", repo.workspace, head);
    } else {
        println!("workspace '{}': clean at {}", repo.workspace, head);
    }
    let changes = snapshot_changes(&mut store, &snap)?;
    if changes.is_empty() {
        if !snap.created {
            println!("no changes in the latest snapshot");
        }
    } else {
        for c in &changes {
            println!("  {} {}", change_word(&c.kind), c.path);
        }
    }
    Ok(())
}

fn cmd_diff(jobs: usize) -> Result<()> {
    let (repo, mut store) = open()?;
    let snap = ensure_snapshot(&repo, &mut store, jobs)?;
    if snap.head.is_none() {
        println!("no snapshots yet");
        return Ok(());
    }
    let changes = snapshot_changes(&mut store, &snap)?;
    if changes.is_empty() {
        println!("no differences");
        return Ok(());
    }
    for change in &changes {
        println!("diff {} ({})", change.path, change_word(&change.kind));
        let old = match change.old {
            Some(id) => blob_bytes(&mut store, &id).unwrap_or_default(),
            None => Vec::new(),
        };
        let new = match change.new {
            Some(id) => blob_bytes(&mut store, &id).unwrap_or_default(),
            None => Vec::new(),
        };
        if is_binary(&old) || is_binary(&new) {
            println!("  binary files differ");
            continue;
        }
        let old_text = String::from_utf8_lossy(&old);
        let new_text = String::from_utf8_lossy(&new);
        for line in diff_text(&old_text, &new_text) {
            match line {
                LineDiff::Del(l) => println!("-{l}"),
                LineDiff::Add(l) => println!("+{l}"),
                LineDiff::Same(_) => {}
            }
        }
    }
    Ok(())
}

fn cmd_log(jobs: usize, limit: usize) -> Result<()> {
    let (repo, mut store) = open()?;
    let snap = ensure_snapshot(&repo, &mut store, jobs)?;
    let Some(head) = snap.head else {
        println!("no snapshots yet in workspace '{}'", repo.workspace);
        return Ok(());
    };
    let mut seen: BTreeSet<speedrun_core::ObjectId> = BTreeSet::new();
    let mut stack = vec![head];
    let mut shown = 0usize;
    while let Some(id) = stack.pop() {
        if !seen.insert(id) {
            continue;
        }
        if limit > 0 && shown >= limit {
            break;
        }
        let c = commit_of(&mut store, id)?;
        shown += 1;
        let first = c.message.lines().next().unwrap_or("");
        println!("{} {} {}", id.short(), format_time(c.time), c.author);
        if c.parents.len() > 1 {
            let ps: Vec<String> = c.parents.iter().map(|p| p.short()).collect();
            println!("  parents: {}", ps.join(", "));
        }
        println!("  {first}");
        for p in c.parents.iter().rev() {
            stack.push(*p);
        }
    }
    Ok(())
}

fn cmd_snapshot(jobs: usize) -> Result<()> {
    let (repo, mut store) = open()?;
    let snap = ensure_snapshot(&repo, &mut store, jobs)?;
    match snap.head {
        Some(h) if snap.created => println!("auto-snapshot {}", h.short()),
        Some(h) => println!("already up to date at {}", h.short()),
        None => println!("nothing to snapshot (empty worktree)"),
    }
    Ok(())
}

fn cmd_workspace(jobs: usize, cmd: WorkspaceCmd) -> Result<()> {
    let (repo, mut store) = open()?;
    match cmd {
        WorkspaceCmd::List => {
            for name in repo.workspace_names()? {
                let head = repo.workspace_head(&name)?;
                let mark = if name == repo.workspace { "*" } else { " " };
                let short = head.map(|h| h.short()).unwrap_or_else(|| "-".into());
                println!(
                    "{mark} {name:<16} {short:<14} {}",
                    repo.worktree_root(&name).display()
                );
            }
            Ok(())
        }
        WorkspaceCmd::New { name } => {
            valid_workspace_name(&name)?;
            // Cheap probes first: a duplicate name must not pay for
            // a snapshot scan (which may even create a commit) on
            // its way to being rejected.
            let root = repo.worktree_root(&name);
            if root.exists() {
                return Err(Fail::new(
                    "speedrun::workspace-exists",
                    format!("workspace '{name}' already exists at {}", root.display()),
                ));
            }
            if repo.ref_path(&name).exists() {
                return Err(Fail::new(
                    "speedrun::workspace-exists",
                    format!("workspace '{name}' already has a ref"),
                )
                .help("pick another name, or remove it with `speedrun workspace remove`"));
            }
            let snap = ensure_snapshot(&repo, &mut store, jobs)?;
            std::fs::create_dir_all(&root)?;
            let pointer = format!(
                "speedrun-dir: {}\nworkspace: {name}\n",
                repo.common.display()
            );
            std::fs::write(root.join(".speedrun"), pointer)?;
            let view = Repo {
                root: root.clone(),
                main_root: repo.main_root.clone(),
                common: repo.common.clone(),
                workspace: name.clone(),
                is_main: false,
            };
            if let Some(head) = snap.head {
                repo.set_workspace_head(&name, head)?;
                checkout_tree(&view, &mut store, snap.tree, None, jobs)?;
            }
            info!(workspace = %name, "workspace created");
            println!("{}", root.display());
            Ok(())
        }
        WorkspaceCmd::Switch { name } => {
            // The is_dir probe is the real condition (a ref-only
            // workspace has no worktree to cd to); the name check
            // only guards path traversal out of .workspaces/.
            let name_ok = name == "main" || valid_workspace_name(&name).is_ok();
            if name_ok {
                let root = repo.worktree_root(&name);
                if root.is_dir() {
                    println!("{}", root.display());
                    return Ok(());
                }
            }
            Err(
                Fail::new("speedrun::no-workspace", format!("no workspace '{name}'"))
                    .help("list them with `speedrun workspace list`"),
            )
        }
        WorkspaceCmd::Remove { name, force } => {
            if name == "main" {
                return Err(Fail::new(
                    "speedrun::remove-main",
                    "the main workspace cannot be removed",
                ));
            }
            let root = repo.worktree_root(&name);
            if !force && root.is_dir() {
                let view = Repo {
                    root: root.clone(),
                    main_root: repo.main_root.clone(),
                    common: repo.common.clone(),
                    workspace: name.clone(),
                    is_main: false,
                };
                let snap = ensure_snapshot(&view, &mut store, jobs)?;
                if snap.created {
                    if let Some(h) = snap.head {
                        println!(
                            "preserved final snapshot {} of workspace '{name}' (its objects stay in the store until gc)",
                            h.short()
                        );
                    }
                }
            }
            if root.exists() {
                std::fs::remove_dir_all(&root)?;
            }
            let _ = std::fs::remove_file(repo.ref_path(&name));
            let _ = std::fs::remove_dir_all(repo.meta_dir(&name));
            println!("removed workspace '{name}'");
            Ok(())
        }
    }
}

fn cmd_merge(jobs: usize, name: String) -> Result<()> {
    let (repo, mut store) = open()?;
    let Some(other) = repo.workspace_head(&name)? else {
        return Err(Fail::new(
            "speedrun::no-workspace",
            format!("workspace '{name}' has no snapshot"),
        ));
    };
    let snap = ensure_snapshot(&repo, &mut store, jobs)?;
    match merge_into(
        &repo,
        &mut store,
        &snap,
        other,
        &format!("workspace '{name}'"),
        jobs,
    )? {
        MergeKind::AlreadyUpToDate => println!("already up to date"),
        MergeKind::FastForward => println!("fast-forward to {}", other.short()),
        MergeKind::Merged(id) => println!("merged workspace '{name}' as {}", id.short()),
    }
    Ok(())
}

fn cmd_restore(jobs: usize, prefix: String) -> Result<()> {
    let (repo, mut store) = open()?;
    let snap = ensure_snapshot(&repo, &mut store, jobs)?;
    let mut found: Vec<speedrun_core::ObjectId> = Vec::new();
    for id in store.scan_objects()? {
        if !id.starts_with_hex(&prefix) {
            continue;
        }
        if matches!(store.get(&id)?, Some(Object::Commit(_))) {
            found.push(id);
        }
    }
    let target = match found.as_slice() {
        [one] => *one,
        [] => {
            return Err(Fail::new(
                "speedrun::no-snapshot",
                format!("no snapshot starts with {prefix:?}"),
            ))
        }
        _ => {
            return Err(Fail::new(
                "speedrun::ambiguous-snapshot",
                format!("{prefix:?} matches {} snapshots", found.len()),
            ))
        }
    };
    let tree = tree_of_commit(&mut store, target)?;
    let parents: Vec<speedrun_core::ObjectId> = snap.head.into_iter().collect();
    let commit = speedrun_core::object::Commit {
        tree,
        parents,
        message: format!("speedrun: restore snapshot {}", target.short()),
        author: repo.author(),
        time: repo::now_secs(),
    };
    let id = store.put(&Object::Commit(commit))?;
    repo.set_head(id)?;
    checkout_tree(&repo, &mut store, tree, Some(&snap.files), jobs)?;
    println!("restored {} as {}", target.short(), id.short());
    Ok(())
}

fn cmd_verify() -> Result<()> {
    let (repo, mut store) = open()?;
    let objects = store.scan_objects()?;
    let mut corrupt: Vec<String> = Vec::new();
    for id in &objects {
        // The file bytes ARE the encoded object and the id is
        // defined as their hash: verify by hashing the raw bytes,
        // no decode/re-encode round trip per object. Non-chunk
        // objects additionally get a structural decode check
        // (chunks are opaque payloads by construction).
        match store.raw_bytes(id) {
            Ok(Some(bytes)) => {
                if speedrun_core::ObjectId::from_bytes(&bytes) != *id
                    || (bytes.first() != Some(&b'C')
                        && speedrun_core::object::Object::decode(&bytes).is_err())
                {
                    corrupt.push(id.to_hex());
                }
            }
            Ok(None) => corrupt.push(id.to_hex()),
            Err(e) => corrupt.push(format!("{} ({e})", id.to_hex())),
        }
    }
    let ws_names = repo.workspace_names()?;
    let mut roots: Vec<speedrun_core::ObjectId> = Vec::new();
    for name in &ws_names {
        if let Some(head) = repo.workspace_head(name)? {
            roots.push(head);
        }
    }
    for (_, _, tree) in cache::artifact_trees(&repo) {
        roots.push(tree);
    }
    let (_, missing_set) =
        speedrun_core::sync::reachable_present(&mut store, &roots, Some(&objects))?;
    let missing: Vec<String> = missing_set.iter().map(|id| id.to_hex()).collect();
    println!(
        "verified {} object(s), {} workspace(s): {} corrupt, {} missing",
        objects.len(),
        ws_names.len(),
        corrupt.len(),
        missing.len()
    );
    if corrupt.is_empty() && missing.is_empty() {
        Ok(())
    } else {
        Err(Fail::new(
            "speedrun::verify-failed",
            "object store failed verification",
        )
        .help(format!(
            "corrupt: {}\nmissing: {}",
            corrupt.join(", "),
            missing.join(", ")
        )))
    }
}

fn cmd_gc() -> Result<()> {
    let (repo, mut store) = open()?;
    let mut roots: Vec<speedrun_core::ObjectId> = Vec::new();
    for name in repo.workspace_names()? {
        if let Some(head) = repo.workspace_head(&name)? {
            roots.push(head);
        }
    }
    for (_, _, tree) in cache::artifact_trees(&repo) {
        roots.push(tree);
    }
    let keep = speedrun_core::sync::reachable_multi(&mut store, &roots)?;
    // Grace period: an unreachable object younger than a day might
    // belong to a put/checkout on another machine whose ref has not
    // replicated here yet. Deleting it would strand that ref.
    let mut removed = 0usize;
    let mut bytes = 0u64;
    let mut skipped_recent = 0usize;
    for id in store.scan_objects()? {
        if !keep.contains(&id) {
            let path = store.path_for(&id);
            let md = std::fs::metadata(&path).ok();
            let recent = md
                .as_ref()
                .and_then(|m| m.modified().ok())
                .map(|mtime| {
                    mtime
                        .elapsed()
                        .map(|d| d.as_secs() < 86_400)
                        .unwrap_or(false)
                })
                .unwrap_or(false);
            if recent {
                skipped_recent += 1;
                continue;
            }
            bytes += md.map(|m| m.len()).unwrap_or(0);
            std::fs::remove_file(&path)?;
            store.note_removed(id);
            removed += 1;
        }
    }
    println!(
        "gc: removed {removed} object(s), freed {bytes} byte(s), kept {skipped_recent} recent unreachable object(s)"
    );
    info!(removed, bytes, "gc");
    Ok(())
}

fn run(cli: Cli) -> Result<()> {
    let jobs = resolve_jobs(cli.jobs);
    match cli.cmd {
        Cmd::Init { path } => {
            init_at(&path)?;
            Ok(())
        }
        Cmd::Clone { src, dst } => {
            let dst = match dst {
                Some(d) => d,
                None => {
                    let base = src
                        .file_name()
                        .map(|s| s.to_string_lossy().into_owned())
                        .filter(|s| !s.is_empty() && s != ".")
                        .unwrap_or_else(|| "speedrun-clone".to_string());
                    let base = base.strip_suffix(".speedrun").unwrap_or(&base).to_string();
                    PathBuf::from(base)
                }
            };
            sync::clone(&src, &dst, jobs)
        }
        Cmd::Status => cmd_status(jobs),
        Cmd::Diff => cmd_diff(jobs),
        Cmd::Snapshot => cmd_snapshot(jobs),
        Cmd::Log { limit } => cmd_log(jobs, limit),
        Cmd::Workspace { cmd } => cmd_workspace(jobs, cmd),
        Cmd::Merge { workspace } => cmd_merge(jobs, workspace),
        Cmd::Restore { snapshot } => cmd_restore(jobs, snapshot),
        Cmd::Sync { cmd } => {
            let (repo, mut store) = open()?;
            match cmd {
                SyncCmd::Push { remote } => {
                    let target = repo.resolve_target(&remote);
                    sync::push(&repo, &mut store, jobs, &PathBuf::from(target))
                }
                SyncCmd::Pull { remote } => {
                    let target = repo.resolve_target(&remote);
                    sync::pull(&repo, &mut store, jobs, &PathBuf::from(target))
                }
                SyncCmd::PushGit { remote } => git::push_git(&repo, &mut store, jobs, &remote),
            }
        }
        Cmd::ImportGit { repo: path } => {
            let cwd = std::env::current_dir()?;
            let (repo, mut store) = match Repo::discover(&cwd) {
                Ok(r) => {
                    let s = r.store();
                    (r, s)
                }
                Err(e) if e.code == "speedrun::not-a-repo" => {
                    let r = init_at(&cwd)?;
                    let s = r.store();
                    (r, s)
                }
                Err(e) => return Err(e),
            };
            git::import_git(&repo, &mut store, jobs, &path)
        }
        Cmd::ExportGit { target } => {
            let (repo, mut store) = open()?;
            git::export_git(&repo, &mut store, jobs, &target)
        }
        Cmd::Remote { cmd } => {
            let (repo, _) = open()?;
            let mut remotes = repo.remotes();
            match cmd {
                RemoteCmd::Add { name, target } => {
                    remotes.insert(name.clone(), target.clone());
                    repo.save_remotes(&remotes)?;
                    println!("remote {name} -> {target}");
                }
                RemoteCmd::List => {
                    for (name, target) in &remotes {
                        println!("{name}\t{target}");
                    }
                }
                RemoteCmd::Remove { name } => {
                    if remotes.remove(&name).is_none() {
                        return Err(Fail::new(
                            "speedrun::no-remote",
                            format!("no remote named {name:?}"),
                        ));
                    }
                    repo.save_remotes(&remotes)?;
                    println!("removed remote {name}");
                }
            }
            Ok(())
        }
        Cmd::Check { all, force } => {
            let (repo, mut store) = open()?;
            checkrun::run_check(&repo, &mut store, jobs, all, force)
        }
        Cmd::Cache { cmd } => {
            let (repo, mut store) = open()?;
            match cmd {
                CacheCmd::Key { files } => {
                    println!("{}", cache::key_from_files(&files)?);
                    Ok(())
                }
                CacheCmd::Put { name, key, paths } => {
                    cache::put(&repo, &mut store, &name, &key, &paths)
                }
                CacheCmd::Get {
                    name,
                    key,
                    latest,
                    dest,
                } => cache::get(&repo, &mut store, &name, key.as_deref(), latest, &dest),
                CacheCmd::List => cache::list(&repo, &mut store),
                CacheCmd::Stats => {
                    let _ = &store;
                    cache::stats(&repo)
                }
                CacheCmd::Prune { max_age_days } => cache::prune(&repo, max_age_days),
            }
        }
        Cmd::Verify => cmd_verify(),
        Cmd::Gc => cmd_gc(),
    }
}

fn main() -> miette::Result<()> {
    miette::set_panic_hook();
    // Parse first: --version/--help and clap errors exit inside
    // parse, before paying for logging setup they never use. And
    // skip EnvFilter parsing when RUST_LOG is unset: a plain INFO
    // max-level is the same filter this binary defaults to, minus
    // the cold parse (measured ~50µs and a strand of first-touch
    // pages per invocation).
    let cli = Cli::parse();
    if std::env::var_os("RUST_LOG").is_some_and(|v| !v.is_empty()) {
        let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
        tracing_subscriber::fmt()
            .with_env_filter(filter)
            .with_writer(std::io::stderr)
            .without_time()
            .with_target(false)
            .try_init()
            .ok();
    } else {
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::INFO)
            .with_writer(std::io::stderr)
            .without_time()
            .with_target(false)
            .try_init()
            .ok();
    }
    run(cli).map_err(miette::Report::new)
}
