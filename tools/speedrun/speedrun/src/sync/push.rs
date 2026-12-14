//! `sync push`: the current workspace's snapshot to a remote.

use std::path::Path;

use speedrun_core::store::Store;
use speedrun_core::sync::is_ancestor;
use tracing::info;

use super::transfer::{copy_plan, plan, ref_in, set_ref_in};
use crate::error::{Fail, Result};
use crate::repo::{ensure_snapshot, init_common, resolve_remote, FsStore, Repo};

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
    if let Some(remote_head) = remote_head.filter(|r| *r != head) {
        let known = store.has(&remote_head).unwrap_or(false);
        if !(known && is_ancestor(store, remote_head, head).unwrap_or(false)) {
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
    let remote = FsStore::new(&common);
    let (plan, dst_present) = plan(store, &remote, head, remote_head)?;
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
