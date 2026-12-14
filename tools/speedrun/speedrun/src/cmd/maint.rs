//! verify and gc: checking the store and pruning it.

use crate::error::{Fail, Result};
use crate::open;
use tracing::info;

pub(crate) fn cmd_verify() -> Result<()> {
    let (repo, mut store) = open()?;
    let objects = store.scan_objects()?;
    let mut corrupt: Vec<String> = Vec::new();
    for id in &objects {
        // The file bytes ARE the encoded object and the id is
        // defined as their hash: verify by hashing the raw bytes,
        // no decode/re-encode round trip per object. Non-chunk
        // objects additionally get a structural decode check
        // (chunks are opaque payloads by construction).
        match store.raw_bytes(id) {
            Ok(Some(bytes)) => {
                if speedrun_core::ObjectId::from_bytes(&bytes) != *id
                    || (bytes.first() != Some(&b'C')
                        && speedrun_core::object::Object::decode(&bytes).is_err())
                {
                    corrupt.push(id.to_hex());
                }
            }
            Ok(None) => corrupt.push(id.to_hex()),
            Err(e) => corrupt.push(format!("{} ({e})", id.to_hex())),
        }
    }
    let ws_names = repo.workspace_names()?;
    let mut roots: Vec<speedrun_core::ObjectId> = Vec::new();
    for name in &ws_names {
        if let Some(head) = repo.workspace_head(name)? {
            roots.push(head);
        }
    }
    for (_, _, tree) in crate::cache::artifact_trees(&repo) {
        roots.push(tree);
    }
    // A merge stopped on conflicts still needs the other side.
    for name in repo.workspace_names()? {
        if let Some(pending) = crate::repo::pending_merge(&repo, &name)? {
            roots.push(pending.other);
        }
    }
    let (_, missing_set) =
        speedrun_core::sync::reachable_present(&mut store, &roots, Some(&objects))?;
    let missing: Vec<String> = missing_set.iter().map(|id| id.to_hex()).collect();
    out!(
        "verified {} object(s), {} workspace(s): {} corrupt, {} missing",
        objects.len(),
        ws_names.len(),
        corrupt.len(),
        missing.len()
    );
    if corrupt.is_empty() && missing.is_empty() {
        Ok(())
    } else {
        Err(Fail::new(
            "speedrun::verify-failed",
            "object store failed verification",
        )
        .help(format!(
            "corrupt: {}\nmissing: {}",
            corrupt.join(", "),
            missing.join(", ")
        )))
    }
}

pub(crate) fn cmd_gc() -> Result<()> {
    let (repo, mut store) = open()?;
    let mut roots: Vec<speedrun_core::ObjectId> = Vec::new();
    for name in repo.workspace_names()? {
        if let Some(head) = repo.workspace_head(&name)? {
            roots.push(head);
        }
    }
    for (_, _, tree) in crate::cache::artifact_trees(&repo) {
        roots.push(tree);
    }
    let keep = speedrun_core::sync::reachable_multi(&mut store, &roots)?;
    // Grace period: an unreachable object younger than a day might
    // belong to a put/checkout on another machine whose ref has not
    // replicated here yet. Deleting it would strand that ref.
    let mut removed = 0usize;
    let mut bytes = 0u64;
    let mut skipped_recent = 0usize;
    for id in store.scan_objects()? {
        if !keep.contains(&id) {
            let path = store.path_for(&id);
            let md = std::fs::metadata(&path).ok();
            let recent = md
                .as_ref()
                .and_then(|m| m.modified().ok())
                .map(|mtime| {
                    mtime
                        .elapsed()
                        .map(|d| d.as_secs() < 86_400)
                        .unwrap_or(false)
                })
                .unwrap_or(false);
            if recent {
                skipped_recent += 1;
                continue;
            }
            bytes += md.map(|m| m.len()).unwrap_or(0);
            std::fs::remove_file(&path)?;
            store.note_removed(id);
            removed += 1;
        }
    }
    out!(
        "gc: removed {removed} object(s), freed {bytes} byte(s), kept {skipped_recent} recent unreachable object(s)"
    );
    info!(removed, bytes, "gc");
    Ok(())
}
