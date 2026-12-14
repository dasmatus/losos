//! Merging another snapshot head into the current workspace.

use super::*;
use crate::error::{Fail, Result};
use speedrun_core::hash::ObjectId;
use speedrun_core::merge::{merge_text_with_markers, merge_trees};
use speedrun_core::object::{Commit, Object, MODE_EXEC, MODE_FILE};
use speedrun_core::store::{blob_bytes, Store};
use speedrun_core::sync::{is_ancestor, merge_base};
use speedrun_core::tree::{flatten_root, ChangeKind, FileMap};
use std::fs;
use tracing::info;

pub enum MergeKind {
    AlreadyUpToDate,
    FastForward,
    Merged(ObjectId),
}

pub fn merge_into(
    repo: &Repo,
    store: &mut FsStore,
    snap: &Snapshot,
    other: ObjectId,
    label: &str,
    jobs: usize,
) -> Result<MergeKind> {
    if let Some(pending) = pending_merge(repo, &repo.workspace)? {
        return Err(Fail::new(
            "speedrun::merge-pending",
            format!("the merge from {} is not finished", pending.label),
        )
        .help(format!(
            "remove the conflict markers from {}, or run `speedrun merge --abort`",
            pending.paths.join(", ")
        )));
    }
    let Some(current) = snap.head else {
        // No local history yet: adopt the other head wholesale.
        let tree = tree_of_commit(store, other)?;
        repo.set_head(other)?;
        checkout_tree(repo, store, tree, Some(&snap.files), jobs)?;
        return Ok(MergeKind::FastForward);
    };
    if current == other {
        return Ok(MergeKind::AlreadyUpToDate);
    }
    // The usual pull: other descends from us. A walk back from other
    // finds us in a few steps; merge_base would read our whole history.
    if is_ancestor(store, current, other)? {
        let tree = tree_of_commit(store, other)?;
        repo.set_head(other)?;
        if !checkout_delta(repo, store, snap.tree, tree)? {
            checkout_tree(repo, store, tree, Some(&snap.files), jobs)?;
        }
        info!(%label, snapshot = %other.short(), "fast-forward");
        return Ok(MergeKind::FastForward);
    }
    // One merge_base decides all three cases: the first ancestor of
    // `current` met walking back from `other` is `other` itself iff
    // other is already contained, and `current` itself iff other
    // fast-forwards from it. (Two is_ancestor walks plus this used
    // to re-traverse the whole history three times.)
    let base = merge_base(store, current, other)?;
    if base == Some(other) {
        return Ok(MergeKind::AlreadyUpToDate);
    }
    if base == Some(current) {
        let tree = tree_of_commit(store, other)?;
        repo.set_head(other)?;
        checkout_tree(repo, store, tree, Some(&snap.files), jobs)?;
        info!(%label, snapshot = %other.short(), "fast-forward");
        return Ok(MergeKind::FastForward);
    }
    let base_tree = match base {
        Some(b) => Some(tree_of_commit(store, b)?),
        None => None,
    };
    let other_tree = tree_of_commit(store, other)?;
    let outcome = merge_trees(store, base_tree, snap.tree, other_tree)?;
    if !outcome.conflicts.is_empty() {
        // Leave the worktree as the merge result: everything that
        // merged, our side of every conflict, and conflict markers in
        // each text file both sides changed. The next snapshot after
        // the markers are gone records the merge with both parents.
        checkout_tree(repo, store, outcome.tree, Some(&snap.files), jobs)?;
        let base_files = match base_tree {
            Some(t) => flatten_root(store, &t)?,
            None => FileMap::new(),
        };
        let ours_files = flatten_root(store, &snap.tree)?;
        let theirs_files = flatten_root(store, &other_tree)?;
        let regular = |m: u32| m == MODE_FILE || m == MODE_EXEC;
        let mut marked: Vec<String> = Vec::new();
        for conflict in &outcome.conflicts {
            let path = &conflict.path;
            let (Some(b), Some(o), Some(t)) = (
                base_files.get(path),
                ours_files.get(path),
                theirs_files.get(path),
            ) else {
                continue;
            };
            if !(regular(b.0) && regular(o.0) && regular(t.0)) {
                continue;
            }
            let (bb, ob, tb) = (
                blob_bytes(store, &b.1)?,
                blob_bytes(store, &o.1)?,
                blob_bytes(store, &t.1)?,
            );
            let ours_label = format!("workspace '{}'", repo.workspace);
            if let Some(text) = merge_text_with_markers(&bb, &ob, &tb, &ours_label, label) {
                fs::write(repo.root.join(path), text)?;
                marked.push(path.clone());
            }
        }
        save_pending_merge(
            repo,
            &PendingMerge {
                other,
                label: label.to_string(),
                paths: marked.clone(),
            },
        )?;
        let detail = outcome
            .conflicts
            .iter()
            .map(|c| format!("  {}", c.reason))
            .collect::<Vec<_>>()
            .join("\n");
        let next = if marked.is_empty() {
            "our side is kept in each; edit as needed, then run any speedrun command to record the merge"
                .to_string()
        } else {
            format!(
                "conflict markers are written into {}; edit them away, then run any speedrun command to record the merge (or `speedrun merge --abort`)",
                marked.join(", ")
            )
        };
        return Err(Fail::new(
            "speedrun::merge-conflict",
            format!(
                "merge from {label} has {} conflict(s)",
                outcome.conflicts.len()
            ),
        )
        .help(format!(
            "the same content changed incompatibly on both sides:\n{detail}\n{next}"
        )));
    }
    let commit = Commit {
        tree: outcome.tree,
        parents: alloc_v(current, other),
        message: format!("speedrun: merge {label}"),
        author: repo.author(),
        time: now_secs(),
    };
    let id = store.put(&Object::Commit(commit))?;
    repo.set_head(id)?;
    checkout_tree(repo, store, outcome.tree, Some(&snap.files), jobs)?;
    info!(%label, snapshot = %id.short(), "merged");
    Ok(MergeKind::Merged(id))
}

pub(crate) fn alloc_v(a: ObjectId, b: ObjectId) -> Vec<ObjectId> {
    vec![a, b]
}

pub fn change_word(kind: &ChangeKind) -> &'static str {
    match kind {
        ChangeKind::Added => "added",
        ChangeKind::Deleted => "deleted",
        ChangeKind::Modified => "modified",
    }
}
