//! `sync push`: the current workspace's snapshot to a remote.

use crate::prelude::*;
use std::path::Path;

use speedrun_core::store::Store;
use tracing::info;

use crate::error::{Fail, Result};
use crate::repo::{FsStore, Repo};

impl Repo {
    pub(crate) fn push(&self, store: &mut FsStore, jobs: usize, remote_path: &Path) -> Result<()> {
        let snap = self.ensure_snapshot(store, jobs)?;
        let Some(head) = snap.head() else {
            return Err(Fail::new(
                "speedrun::nothing-to-push",
                "the current workspace has no snapshot yet (its worktree is empty)",
            ));
        };
        let common = if let Some(c) = remote_path.resolve_remote() {
            c
        } else {
            // A push to a fresh path creates the bare remote there.
            remote_path.init_common()?;
            remote_path.to_path_buf()
        };
        let remote_head = common.ref_in(self.workspace());
        if let Some(remote_head) = remote_head.filter(|r| *r != head) {
            let known = store.has(&remote_head).unwrap_or(false);
            if !(known && store.is_ancestor(remote_head, head).unwrap_or(false)) {
                return Err(Fail::new(
                    "speedrun::non-fast-forward",
                    format!(
                        "remote workspace '{}' has diverged from your snapshot",
                        self.workspace()
                    ),
                )
                .help("run `speedrun sync pull <remote>` to merge first, then push again"));
            }
        }
        let remote = FsStore::new(&common);
        let (plan, dst_present) = store.plan_copy(&remote, head, remote_head)?;
        let count = plan.len();
        let bytes = store.copy_plan(&remote, &plan, jobs, dst_present.as_ref())?;
        common.set_ref_in(self.workspace(), head)?;
        info!(workspace = %self.workspace(), objects = count, bytes, "push");
        out!(
            "pushed {} {} object(s), {} byte(s) to {}",
            self.workspace(),
            count,
            bytes,
            remote_path.display()
        );
        Ok(())
    }
}
