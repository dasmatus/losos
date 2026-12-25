//! status and snapshot: what changed in the worktree.

use super::Session;
use crate::error::Result;
use crate::prelude::*;
use crate::repo::Repo;

impl Session {
    pub(crate) fn status(&self) -> Result<()> {
        let (repo, mut store) = Repo::open_current()?;
        let snap = repo.ensure_snapshot(&mut store, self.jobs())?;
        let head = snap.head().map_or_else(|| "-".into(), |h| h.short());
        if snap.created() {
            out!("workspace '{}': auto-snapshot {}", repo.workspace(), head);
        } else if let Some(pending) = repo.pending_merge(repo.workspace())? {
            out!(
                "workspace '{}': merging {} onto {}; conflict markers left in:",
                repo.workspace(),
                pending.label(),
                head
            );
            for path in repo.unresolved_paths(&pending) {
                out!("  {path}");
            }
            out!("the latest snapshot's changes:");
        } else {
            out!("workspace '{}': clean at {}", repo.workspace(), head);
        }
        let changes = store.snapshot_changes(&snap)?;
        if changes.is_empty() {
            if !snap.created() {
                out!("no changes in the latest snapshot");
            }
        } else {
            for c in &changes {
                out!("  {} {}", c.kind().word(), c.path());
            }
        }
        Ok(())
    }

    pub(crate) fn snapshot(&self) -> Result<()> {
        let (repo, mut store) = Repo::open_current()?;
        let snap = repo.ensure_snapshot(&mut store, self.jobs())?;
        match snap.head() {
            Some(h) if snap.created() => out!("auto-snapshot {}", h.short()),
            Some(h) => out!("already up to date at {}", h.short()),
            None => out!("nothing to snapshot (empty worktree)"),
        }
        Ok(())
    }
}
