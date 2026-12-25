//! `sync pull`: fetch the remote's copy of this workspace and merge.

use crate::prelude::*;
use std::path::Path;

use tracing::info;

use crate::error::{Fail, Result};
use crate::repo::{FsStore, MergeKind, Repo};

impl Repo {
    pub(crate) fn pull(&self, store: &mut FsStore, jobs: usize, remote_path: &Path) -> Result<()> {
        let snap = self.ensure_snapshot(store, jobs)?;
        let Some(common) = remote_path.resolve_remote() else {
            return Err(Fail::new(
                "speedrun::no-remote",
                format!("{} is not a speedrun remote", remote_path.display()),
            )
            .help("push there first, or pass a bare speedrun directory"));
        };
        let Some(remote_head) = common.ref_in(self.workspace()) else {
            return Err(Fail::new(
                "speedrun::no-remote-workspace",
                format!("remote has no workspace '{}'", self.workspace()),
            ));
        };
        let mut remote = FsStore::new(&common);
        // The mirror of push: when the remote moved on from our head, fetch
        // the tree delta instead of scanning our store and walking theirs.
        let (plan, dst_present) = remote.plan_copy(store, remote_head, snap.head())?;
        let count = plan.len();
        let bytes = remote.copy_plan(store, &plan, jobs, dst_present.as_ref())?;
        info!(workspace = %self.workspace(), objects = count, bytes, "fetch");
        out!("fetched {count} object(s), {bytes} byte(s)");
        match self.merge_into(store, &snap, remote_head, "the remote", jobs)? {
            MergeKind::AlreadyUpToDate => out!("already up to date"),
            MergeKind::FastForward => out!("fast-forward to {}", remote_head.short()),
            MergeKind::Merged(id) => out!("merged as {}", id.short()),
        }
        Ok(())
    }
}
