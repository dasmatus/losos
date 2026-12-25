//! merge, merge --abort and restore.

use super::Session;
use crate::error::{Fail, Result};
use crate::prelude::*;
use crate::repo::MergeKind;
use crate::repo::Repo;
use speedrun_core::object::Object;
use speedrun_core::store::Store;

impl Session {
    pub(crate) fn merge(&self, name: &str) -> Result<()> {
        let (repo, mut store) = Repo::open_current()?;
        let Some(other) = repo.workspace_head(name)? else {
            return Err(Fail::new(
                "speedrun::no-workspace",
                format!("workspace '{name}' has no snapshot"),
            ));
        };
        let snap = repo.ensure_snapshot(&mut store, self.jobs())?;
        match repo.merge_into(
            &mut store,
            &snap,
            other,
            &format!("workspace '{name}'"),
            self.jobs(),
        )? {
            MergeKind::AlreadyUpToDate => out!("already up to date"),
            MergeKind::FastForward => out!("fast-forward to {}", other.short()),
            MergeKind::Merged(id) => out!("merged workspace '{name}' as {}", id.short()),
        }
        Ok(())
    }

    pub(crate) fn merge_abort(&self) -> Result<()> {
        let (repo, mut store) = Repo::open_current()?;
        let Some(pending) = repo.pending_merge(repo.workspace())? else {
            return Err(Fail::new(
                "speedrun::no-merge",
                "no merge is waiting in this workspace",
            ));
        };
        // With markers left this does not snapshot; it lists the worktree
        // so the checkout below removes what the merge added.
        let snap = repo.ensure_snapshot(&mut store, self.jobs())?;
        if repo.pending_merge(repo.workspace())?.is_none() {
            // Every marker was already gone: that snapshot recorded it.
            return Err(Fail::new(
                "speedrun::no-merge",
                format!(
                    "the merge from {} was already recorded as {}",
                    pending.label(),
                    snap.head().map_or_default(|h| h.short())
                ),
            )
            .help("`speedrun restore <snapshot>` goes back to the snapshot before it"));
        }
        let Some(head) = snap.head() else {
            repo.clear_pending_merge()?;
            return Ok(());
        };
        let tree = store.commit_of(&head)?.tree();
        repo.checkout_tree(&mut store, tree, Some(snap.files()), self.jobs())?;
        repo.clear_pending_merge()?;
        out!(
            "dropped the merge from {}; back at {}",
            pending.label(),
            head.short()
        );
        Ok(())
    }

    pub(crate) fn restore(&self, prefix: &str) -> Result<()> {
        let (repo, mut store) = Repo::open_current()?;
        let snap = repo.ensure_snapshot(&mut store, self.jobs())?;
        let mut found: Vec<speedrun_core::ObjectId> = Vec::new();
        for id in store.scan_objects() {
            if !id.starts_with_hex(prefix) {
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
        let tree = store.commit_of(&target)?.tree();
        let parents: Vec<speedrun_core::ObjectId> = snap.head().into_iter().collect();
        let commit = speedrun_core::object::Commit::build()
            .tree(tree)
            .parents(parents)
            .message(format!("speedrun: restore snapshot {}", target.short()))
            .author(repo.author())
            .time(crate::repo::UnixSecs::now().value())
            .git(None)
            .done();
        let id = store.put(&Object::Commit(commit))?;
        repo.set_head(id)?;
        repo.checkout_tree(&mut store, tree, Some(snap.files()), self.jobs())?;
        out!("restored {} as {}", target.short(), id.short());
        Ok(())
    }
}
