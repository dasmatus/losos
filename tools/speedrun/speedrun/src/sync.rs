//! Sync for the current workspace against a bare speedrun directory
//! (or a repo root). The transfer set is planned by core: objects
//! the far side already stores — from any workspace, any past push —
//! are never sent again, and content-defined chunks make a one-line
//! edit a handful of small objects. Every sync prints its object
//! and byte counts so the cheapness is checkable, not asserted.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs;
use std::path::Path;
use std::sync::Arc;

use speedrun_core::hash::ObjectId;
use speedrun_core::store::Store;
use speedrun_core::sync::{is_ancestor, plan_delta, plan_transfer};
use tracing::info;

use crate::error::{Fail, Result};
use crate::repo::{
    checkout_tree, commit_of, ensure_snapshot, init_common, merge_into, resolve_remote,
    tree_of_commit, FsStore, MergeKind, Repo,
};

fn ref_in(common: &Path, workspace: &str) -> Option<ObjectId> {
    fs::read_to_string(common.join("refs/workspaces").join(workspace))
        .ok()
        .and_then(|t| ObjectId::from_hex(t.trim()).ok())
}

fn set_ref_in(common: &Path, workspace: &str, id: ObjectId) -> Result<()> {
    crate::repo::write_ref(&common.join("refs/workspaces").join(workspace), id)
}

fn copy_plan(
    src: &FsStore,
    dst: &FsStore,
    plan: &[ObjectId],
    jobs: usize,
    dst_present: Option<&Arc<HashSet<ObjectId>>>,
) -> Result<u64> {
    if plan.is_empty() {
        return Ok(0);
    }
    use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
    use std::sync::Mutex;
    let next = AtomicUsize::new(0);
    let total = AtomicU64::new(0);
    let failed = AtomicBool::new(false);
    let err: Mutex<Option<String>> = Mutex::new(None);
    let src_common = src.common.clone();
    let dst_common = dst.common.clone();
    let workers = jobs.max(1).min(plan.len());
    std::thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(|| {
                let mut mine_src = FsStore::new(&src_common);
                // Destination seeded from the caller's scan, shared:
                // a per-worker lazy scan would re-read the whole
                // remote objects dir once per thread.
                // Without a known set the destination checks each object
                // by its path as it arrives.
                let mut mine_dst = match dst_present {
                    Some(p) => FsStore::with_shared_present(&dst_common, p.clone()),
                    None => FsStore::new(&dst_common),
                };
                loop {
                    if failed.load(Ordering::SeqCst) {
                        break;
                    }
                    let i = next.fetch_add(1, Ordering::SeqCst);
                    if i >= plan.len() {
                        break;
                    }
                    match mine_src.copy_raw_to(&plan[i], &mut mine_dst) {
                        Ok(n) => {
                            total.fetch_add(n, Ordering::SeqCst);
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
        return Err(Fail::new("speedrun::sync", msg));
    }
    Ok(total.load(Ordering::SeqCst))
}

pub fn push(repo: &Repo, store: &mut FsStore, jobs: usize, remote_path: &Path) -> Result<()> {
    let snap = ensure_snapshot(repo, store, jobs)?;
    let Some(head) = snap.head else {
        return Err(Fail::new(
            "speedrun::nothing-to-push",
            "the current workspace has no snapshot yet (its worktree is empty)",
        ));
    };
    let common = match resolve_remote(remote_path) {
        Some(c) => c,
        None => {
            // A push to a fresh path creates the bare remote there.
            init_common(remote_path)?;
            remote_path.to_path_buf()
        }
    };
    let remote_head = ref_in(&common, &repo.workspace);
    if let Some(remote_head) = remote_head {
        if remote_head != head {
            let known = store.has(&remote_head).unwrap_or(false);
            let ff = known && is_ancestor(store, remote_head, head).unwrap_or(false);
            if !ff {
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
    }
    let remote = FsStore::new(&common);
    // The remote holds everything its head reaches (a ref moves only
    // after its objects landed), so a fast-forward sends the tree delta
    // and checks each object on arrival, with no scan of the remote and
    // no walk of the whole history. Anything else plans against a scan.
    let delta = match remote_head {
        Some(base) if base == head => Some(Vec::new()),
        Some(base) => plan_delta(store, head, base, 4096)?,
        None => None,
    };
    let (plan, dst_present) = match delta {
        Some(plan) => (plan, None),
        None => {
            let have = remote.scan_objects()?;
            let plan = plan_transfer(store, head, &have)?;
            let present: Arc<HashSet<ObjectId>> = Arc::new(have.iter().copied().collect());
            (plan, Some(present))
        }
    };
    let count = plan.len();
    let bytes = copy_plan(store, &remote, &plan, jobs, dst_present.as_ref())?;
    set_ref_in(&common, &repo.workspace, head)?;
    info!(workspace = %repo.workspace, objects = count, bytes, "push");
    out!(
        "pushed {} {} object(s), {} byte(s) to {}",
        repo.workspace,
        count,
        bytes,
        remote_path.display()
    );
    Ok(())
}

pub fn pull(repo: &Repo, store: &mut FsStore, jobs: usize, remote_path: &Path) -> Result<()> {
    let snap = ensure_snapshot(repo, store, jobs)?;
    let Some(common) = resolve_remote(remote_path) else {
        return Err(Fail::new(
            "speedrun::no-remote",
            format!("{} is not a speedrun remote", remote_path.display()),
        )
        .help("push there first, or pass a bare speedrun directory"));
    };
    let Some(remote_head) = ref_in(&common, &repo.workspace) else {
        return Err(Fail::new(
            "speedrun::no-remote-workspace",
            format!("remote has no workspace '{}'", repo.workspace),
        ));
    };
    let mut remote = FsStore::new(&common);
    // The mirror of push: when the remote moved on from our head, fetch
    // the tree delta instead of scanning our store and walking theirs.
    let delta = match snap.head {
        Some(base) if base == remote_head => Some(Vec::new()),
        Some(base) => plan_delta(&mut remote, remote_head, base, 4096)?,
        None => None,
    };
    let (plan, dst_present) = match delta {
        Some(plan) => (plan, None),
        None => {
            let have = store.scan_objects()?;
            let plan = plan_transfer(&mut remote, remote_head, &have)?;
            let present: Arc<HashSet<ObjectId>> = Arc::new(have.iter().copied().collect());
            (plan, Some(present))
        }
    };
    let count = plan.len();
    let bytes = copy_plan(&remote, store, &plan, jobs, dst_present.as_ref())?;
    info!(workspace = %repo.workspace, objects = count, bytes, "fetch");
    out!("fetched {count} object(s), {bytes} byte(s)");
    match merge_into(repo, store, &snap, remote_head, "the remote", jobs)? {
        MergeKind::AlreadyUpToDate => out!("already up to date"),
        MergeKind::FastForward => out!("fast-forward to {}", remote_head.short()),
        MergeKind::Merged(id) => out!("merged as {}", id.short()),
    }
    Ok(())
}

pub fn clone(src_path: &Path, dst: &Path, jobs: usize) -> Result<()> {
    let Some(common) = resolve_remote(src_path) else {
        return Err(Fail::new(
            "speedrun::no-remote",
            format!("{} is not a speedrun remote", src_path.display()),
        ));
    };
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
    fs::create_dir_all(dst)?;
    init_common(&dst.join(".speedrun"))?;

    let mut remote = FsStore::new(&common);
    // The destination was just initialised above and clone refused
    // a non-empty one: provably empty, no scan to seed from.
    let mut local = FsStore::new_known_empty(&dst.join(".speedrun"));

    // Every remote workspace comes over, objects shared once.
    let mut names: BTreeSet<String> = BTreeSet::new();
    let refs_dir = common.join("refs/workspaces");
    if let Ok(rd) = fs::read_dir(&refs_dir) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if !name.ends_with(".tmp") {
                names.insert(name);
            }
        }
    }
    // One multi-root plan over all heads (the fresh local store is
    // provably empty: clone refused a non-empty destination), one
    // parallel copy, then every ref — instead of a store scan and a
    // full re-traversal per workspace.
    let mut heads: Vec<(String, ObjectId)> = Vec::new();
    for name in &names {
        if let Some(head) = ref_in(&common, name) {
            heads.push((name.clone(), head));
        }
    }
    let head_ids: Vec<ObjectId> = heads.iter().map(|(_, h)| *h).collect();
    let plan = speedrun_core::sync::plan_transfer_multi(&mut remote, &head_ids, &BTreeSet::new())?;
    let total_objects = plan.len();
    let total_bytes = copy_plan(
        &remote,
        &local,
        &plan,
        jobs,
        Some(&Arc::new(HashSet::new())),
    )?;
    for (name, head) in &heads {
        set_ref_in(&dst.join(".speedrun"), name, *head)?;
    }

    let repo = Repo {
        root: dst.to_path_buf(),
        main_root: dst.to_path_buf(),
        common: dst.join(".speedrun"),
        workspace: "main".to_string(),
        is_main: true,
    };
    let main_head = heads
        .iter()
        .find(|(n, _)| n == "main")
        .or_else(|| heads.first())
        .map(|(_, h)| *h);
    let mut reflink: BTreeMap<ObjectId, std::path::PathBuf> = BTreeMap::new();
    if let Some(head) = main_head {
        if !heads.iter().any(|(n, _)| n == "main") {
            repo.set_workspace_head("main", head)?;
        }
        let tree = tree_of_commit(&mut local, head)?;
        checkout_tree(&repo, &mut local, tree, None, jobs)?;
        reflink = crate::repo::reflink_registry(&mut local, &repo.root, tree)?;
    }
    for (name, head) in &heads {
        if name == "main" {
            continue;
        }
        let root = repo.worktree_root(name);
        fs::create_dir_all(&root)?;
        let pointer = format!(
            "speedrun-dir: {}\nworkspace: {}\n",
            repo.common.display(),
            name
        );
        fs::write(root.join(".speedrun"), pointer)?;
        let view = Repo {
            root: root.clone(),
            main_root: repo.main_root.clone(),
            common: repo.common.clone(),
            workspace: name.clone(),
            is_main: false,
        };
        let tree = tree_of_commit(&mut local, *head)?;
        crate::repo::checkout_tree_ex(&view, &mut local, tree, None, true, jobs, Some(&reflink))?;
    }

    info!(objects = total_objects, bytes = total_bytes, "clone");
    out!(
        "cloned {} object(s), {} byte(s), {} workspace(s) into {}",
        total_objects,
        total_bytes,
        names.len(),
        dst.display()
    );
    let _ = commit_of;
    Ok(())
}
