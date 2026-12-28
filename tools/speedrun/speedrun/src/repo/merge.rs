//! Merging another snapshot head into the current workspace.

use super::{FsStore, History, MergeTrees, Objects, PendingMerge, Repo, Snapshot};
use crate::error::{Fail, Result};
use speedrun_core::hash::ObjectId;
use speedrun_core::object::{Commit, Object};
use speedrun_core::store::Store;
use speedrun_core::tree::ChangeKind;
use tracing::info;

pub(crate) enum MergeKind {
    AlreadyUpToDate,
    FastForward,
    Merged(ObjectId),
}

impl Repo {
    pub(crate) fn merge_into(
        &self,
        store: &mut FsStore,
        snap: &Snapshot,
        other: ObjectId,
        label: &str,
        jobs: usize,
    ) -> Result<MergeKind> {
        if let Some(pending) = self.pending_merge(self.workspace())? {
            return Err(Fail::new(
                "speedrun::merge-pending",
                format!("the merge from {} is not finished", pending.label()),
            )
            .help(format!(
                "remove the conflict markers from {}, or run `speedrun merge --abort`",
                pending.paths().join(", ")
            )));
        }
        let Some(current) = snap.head() else {
            // No local history yet: adopt the other head wholesale.
            let tree = store.commit_of(&other)?.tree();
            self.set_head(other)?;
            self.checkout_tree(store, tree, Some(snap.files()), jobs)?;
            return Ok(MergeKind::FastForward);
        };
        if current == other {
            return Ok(MergeKind::AlreadyUpToDate);
        }
        // The usual pull: other descends from us. A walk back from other
        // finds us in a few steps; merge_base would read our whole history.
        if store.is_ancestor(current, other)? {
            let tree = store.commit_of(&other)?.tree();
            self.set_head(other)?;
            if !self.checkout_delta(store, snap.tree(), tree)? {
                self.checkout_tree(store, tree, Some(snap.files()), jobs)?;
            }
            info!(%label, snapshot = %other.short(), "fast-forward");
            return Ok(MergeKind::FastForward);
        }
        // One merge_base decides all three cases: the first ancestor of
        // `current` met walking back from `other` is `other` itself iff
        // other is already contained, and `current` itself iff other
        // fast-forwards from it. (Two is_ancestor walks plus this used
        // to re-traverse the whole history three times.)
        let base = store.merge_base(current, other)?;
        if base == Some(other) {
            return Ok(MergeKind::AlreadyUpToDate);
        }
        if base == Some(current) {
            let tree = store.commit_of(&other)?.tree();
            self.set_head(other)?;
            self.checkout_tree(store, tree, Some(snap.files()), jobs)?;
            info!(%label, snapshot = %other.short(), "fast-forward");
            return Ok(MergeKind::FastForward);
        }
        let base_tree = match base {
            Some(b) => Some(store.commit_of(&b)?.tree()),
            None => None,
        };
        let other_tree = store.commit_of(&other)?.tree();
        let outcome = store.merge_trees(base_tree, snap.tree(), other_tree)?;
        if !outcome.conflicts().is_empty() {
            // Leave the worktree as the merge result: everything that
            // merged, our side of every conflict, and conflict markers in
            // each text file both sides changed. The next snapshot after
            // the markers are gone records the merge with both parents.
            self.checkout_tree(store, outcome.tree(), Some(snap.files()), jobs)?;
            let trees = (base_tree, snap.tree(), other_tree);
            let marked = self.mark_conflicts(store, trees, outcome.conflicts(), label)?;
            self.save_pending_merge(
                &PendingMerge::build()
                    .other(other)
                    .label(label.to_string())
                    .paths(marked.clone())
                    .done(),
            )?;
            return Err(Fail::merge_conflict(label, outcome.conflicts(), &marked));
        }
        let commit = Commit::build()
            .tree(outcome.tree())
            .parents(vec![current, other])
            .message(format!("speedrun: merge {label}"))
            .author(self.author())
            .time(crate::repo::UnixSecs::now().value())
            .git(None)
            .done();
        let id = store.put(&Object::Commit(commit))?;
        self.set_head(id)?;
        self.checkout_tree(store, outcome.tree(), Some(snap.files()), jobs)?;
        info!(%label, snapshot = %id.short(), "merged");
        Ok(MergeKind::Merged(id))
    }
}

pub(crate) trait ChangeWord {
    fn word(&self) -> &'static str;
}

impl ChangeWord for ChangeKind {
    fn word(&self) -> &'static str {
        match self {
            ChangeKind::Added => "added",
            ChangeKind::Deleted => "deleted",
            ChangeKind::Modified => "modified",
        }
    }
}
