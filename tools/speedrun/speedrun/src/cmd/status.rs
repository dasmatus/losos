//! status, diff and snapshot: what changed in the worktree.

use super::Session;
use crate::error::Result;
use crate::prelude::*;
use crate::repo::FsStore;
use crate::repo::Repo;

use speedrun_core::diff::LineDiff;

impl Session {
    pub(crate) fn status(&self) -> Result<()> {
        let (repo, mut store) = Repo::open_current()?;
        let snap = repo.ensure_snapshot(&mut store, self.jobs)?;
        let head = snap.head.map_or_else(|| "-".into(), |h| h.short());
        if snap.created {
            out!("workspace '{}': auto-snapshot {}", repo.workspace, head);
        } else if let Some(pending) = repo.pending_merge(&repo.workspace)? {
            out!(
                "workspace '{}': merging {} onto {}; conflict markers left in:",
                repo.workspace,
                pending.label,
                head
            );
            for path in repo.unresolved_paths(&pending) {
                out!("  {path}");
            }
            out!("the latest snapshot's changes:");
        } else {
            out!("workspace '{}': clean at {}", repo.workspace, head);
        }
        let changes = store.snapshot_changes(&snap)?;
        if changes.is_empty() {
            if !snap.created {
                out!("no changes in the latest snapshot");
            }
        } else {
            for c in &changes {
                out!("  {} {}", c.kind.word(), c.path);
            }
        }
        Ok(())
    }

    pub(crate) fn snapshot(&self) -> Result<()> {
        let (repo, mut store) = Repo::open_current()?;
        let snap = repo.ensure_snapshot(&mut store, self.jobs)?;
        match snap.head {
            Some(h) if snap.created => out!("auto-snapshot {}", h.short()),
            Some(h) => out!("already up to date at {}", h.short()),
            None => out!("nothing to snapshot (empty worktree)"),
        }
        Ok(())
    }
}

impl Repo {
    /// The latest snapshot's changes, as recorded: like `log` (and `git
    /// show`), diff reads history and does not scan the worktree; status
    /// or snapshot record pending edits first.
    pub(crate) fn diff(&self, store: &mut FsStore) -> Result<()> {
        let Some(head) = self.head_id()? else {
            out!("no snapshots yet");
            return Ok(());
        };
        let commit = store.commit_of(&head)?;
        let parent_tree = match commit.parents.first() {
            Some(p) => Some(store.commit_of(p)?.tree),
            None => None,
        };
        let changes = store.changed_paths(parent_tree, Some(commit.tree))?;
        if changes.is_empty() {
            out!("no differences");
            return Ok(());
        }
        for change in &changes {
            out!("diff {} ({})", change.path, change.kind.word());
            let old = match change.old {
                Some(id) => store.blob_bytes(&id).unwrap_or_default(),
                None => Vec::new(),
            };
            let new = match change.new {
                Some(id) => store.blob_bytes(&id).unwrap_or_default(),
                None => Vec::new(),
            };
            if old.is_binary() || new.is_binary() {
                out!("  binary files differ");
                continue;
            }
            let old_text = String::from_utf8_lossy(&old);
            let new_text = String::from_utf8_lossy(&new);
            for line in old_text.diff_text(&new_text) {
                match line {
                    LineDiff::Del(l) => out!("-{l}"),
                    LineDiff::Add(l) => out!("+{l}"),
                    LineDiff::Same(_) => {}
                }
            }
        }
        Ok(())
    }
}
