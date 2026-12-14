//! merge, merge --abort and restore.

use crate::error::{Fail, Result};
use crate::open;
use crate::repo::{checkout_tree, ensure_snapshot, merge_into, tree_of_commit, MergeKind};
use speedrun_core::object::Object;
use speedrun_core::store::Store;

pub(crate) fn cmd_merge(jobs: usize, name: String) -> Result<()> {
    let (repo, mut store) = open()?;
    let Some(other) = repo.workspace_head(&name)? else {
        return Err(Fail::new(
            "speedrun::no-workspace",
            format!("workspace '{name}' has no snapshot"),
        ));
    };
    let snap = ensure_snapshot(&repo, &mut store, jobs)?;
    match merge_into(
        &repo,
        &mut store,
        &snap,
        other,
        &format!("workspace '{name}'"),
        jobs,
    )? {
        MergeKind::AlreadyUpToDate => out!("already up to date"),
        MergeKind::FastForward => out!("fast-forward to {}", other.short()),
        MergeKind::Merged(id) => out!("merged workspace '{name}' as {}", id.short()),
    }
    Ok(())
}

pub(crate) fn cmd_merge_abort(jobs: usize) -> Result<()> {
    let (repo, mut store) = open()?;
    let Some(pending) = crate::repo::pending_merge(&repo, &repo.workspace)? else {
        return Err(Fail::new(
            "speedrun::no-merge",
            "no merge is waiting in this workspace",
        ));
    };
    // With markers left this does not snapshot; it lists the worktree
    // so the checkout below removes what the merge added.
    let snap = ensure_snapshot(&repo, &mut store, jobs)?;
    if crate::repo::pending_merge(&repo, &repo.workspace)?.is_none() {
        // Every marker was already gone: that snapshot recorded it.
        return Err(Fail::new(
            "speedrun::no-merge",
            format!(
                "the merge from {} was already recorded as {}",
                pending.label,
                snap.head.map(|h| h.short()).unwrap_or_default()
            ),
        )
        .help("`speedrun restore <snapshot>` goes back to the snapshot before it"));
    }
    let Some(head) = snap.head else {
        crate::repo::clear_pending_merge(&repo)?;
        return Ok(());
    };
    let tree = tree_of_commit(&mut store, head)?;
    checkout_tree(&repo, &mut store, tree, Some(&snap.files), jobs)?;
    crate::repo::clear_pending_merge(&repo)?;
    out!(
        "dropped the merge from {}; back at {}",
        pending.label,
        head.short()
    );
    Ok(())
}

pub(crate) fn cmd_restore(jobs: usize, prefix: String) -> Result<()> {
    let (repo, mut store) = open()?;
    let snap = ensure_snapshot(&repo, &mut store, jobs)?;
    let mut found: Vec<speedrun_core::ObjectId> = Vec::new();
    for id in store.scan_objects()? {
        if !id.starts_with_hex(&prefix) {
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
    let tree = tree_of_commit(&mut store, target)?;
    let parents: Vec<speedrun_core::ObjectId> = snap.head.into_iter().collect();
    let commit = speedrun_core::object::Commit {
        tree,
        parents,
        message: format!("speedrun: restore snapshot {}", target.short()),
        author: repo.author(),
        time: crate::repo::now_secs(),
    };
    let id = store.put(&Object::Commit(commit))?;
    repo.set_head(id)?;
    checkout_tree(&repo, &mut store, tree, Some(&snap.files), jobs)?;
    out!("restored {} as {}", target.short(), id.short());
    Ok(())
}
