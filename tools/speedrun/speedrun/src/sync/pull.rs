//! `sync pull`: fetch the remote's copy of this workspace and merge.

use std::path::Path;

use tracing::info;

use super::transfer::{copy_plan, plan, ref_in};
use crate::error::{Fail, Result};
use crate::repo::{ensure_snapshot, merge_into, resolve_remote, FsStore, MergeKind, Repo};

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
    let (plan, dst_present) = plan(&mut remote, store, remote_head, snap.head)?;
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
