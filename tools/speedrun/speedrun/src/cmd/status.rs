//! status, diff and snapshot: what changed in the worktree.

use crate::error::Result;
use crate::open;
use crate::repo::{change_word, commit_of, ensure_snapshot, snapshot_changes};
use speedrun_core::diff::{diff_text, is_binary, LineDiff};
use speedrun_core::store::blob_bytes;

pub(crate) fn cmd_status(jobs: usize) -> Result<()> {
    let (repo, mut store) = open()?;
    let snap = ensure_snapshot(&repo, &mut store, jobs)?;
    let head = snap.head.map(|h| h.short()).unwrap_or_else(|| "-".into());
    if snap.created {
        out!("workspace '{}': auto-snapshot {}", repo.workspace, head);
    } else if let Some(pending) = crate::repo::pending_merge(&repo, &repo.workspace)? {
        out!(
            "workspace '{}': merging {} onto {}; conflict markers left in:",
            repo.workspace,
            pending.label,
            head
        );
        for path in crate::repo::unresolved_paths(&repo, &pending) {
            out!("  {path}");
        }
        out!("the latest snapshot's changes:");
    } else {
        out!("workspace '{}': clean at {}", repo.workspace, head);
    }
    let changes = snapshot_changes(&mut store, &snap)?;
    if changes.is_empty() {
        if !snap.created {
            out!("no changes in the latest snapshot");
        }
    } else {
        for c in &changes {
            out!("  {} {}", change_word(&c.kind), c.path);
        }
    }
    Ok(())
}

/// The latest snapshot's changes, as recorded: like `log` (and `git
/// show`), diff reads history and does not scan the worktree; status
/// or snapshot record pending edits first.
pub(crate) fn cmd_diff() -> Result<()> {
    let (repo, mut store) = open()?;
    let Some(head) = repo.head_id()? else {
        out!("no snapshots yet");
        return Ok(());
    };
    let commit = commit_of(&mut store, head)?;
    let parent_tree = match commit.parents.first() {
        Some(p) => Some(crate::repo::tree_of_commit(&mut store, *p)?),
        None => None,
    };
    let changes = speedrun_core::tree::changed_paths(&mut store, parent_tree, Some(commit.tree))?;
    if changes.is_empty() {
        out!("no differences");
        return Ok(());
    }
    for change in &changes {
        out!("diff {} ({})", change.path, change_word(&change.kind));
        let old = match change.old {
            Some(id) => blob_bytes(&mut store, &id).unwrap_or_default(),
            None => Vec::new(),
        };
        let new = match change.new {
            Some(id) => blob_bytes(&mut store, &id).unwrap_or_default(),
            None => Vec::new(),
        };
        if is_binary(&old) || is_binary(&new) {
            out!("  binary files differ");
            continue;
        }
        let old_text = String::from_utf8_lossy(&old);
        let new_text = String::from_utf8_lossy(&new);
        for line in diff_text(&old_text, &new_text) {
            match line {
                LineDiff::Del(l) => out!("-{l}"),
                LineDiff::Add(l) => out!("+{l}"),
                LineDiff::Same(_) => {}
            }
        }
    }
    Ok(())
}

pub(crate) fn cmd_snapshot(jobs: usize) -> Result<()> {
    let (repo, mut store) = open()?;
    let snap = ensure_snapshot(&repo, &mut store, jobs)?;
    match snap.head {
        Some(h) if snap.created => out!("auto-snapshot {}", h.short()),
        Some(h) => out!("already up to date at {}", h.short()),
        None => out!("nothing to snapshot (empty worktree)"),
    }
    Ok(())
}
