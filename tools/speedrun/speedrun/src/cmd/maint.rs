//! verify and gc: checking the store and pruning it.

use super::Session;
use crate::error::{Fail, Result};
use crate::prelude::*;
use crate::repo::FsStore;
use crate::repo::Repo;
use tracing::info;

impl Session {}

impl Repo {
    pub(crate) fn verify(&self, store: &mut FsStore) -> Result<()> {
        let objects = store.scan_objects();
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
        let ws_names = self.workspace_names();
        let mut roots: Vec<speedrun_core::ObjectId> = Vec::new();
        for name in &ws_names {
            if let Some(head) = self.workspace_head(name)? {
                roots.push(head);
            }
        }
        for (_, _, tree) in self.artifact_trees() {
            roots.push(tree);
        }
        // A store that mirrors git keeps every git ref (tags included).
        roots.extend(crate::mirror::Mirror::new(self.common()).roots()?);
        // A merge stopped on conflicts still needs the other side.
        for name in self.workspace_names() {
            if let Some(pending) = self.pending_merge(&name)? {
                roots.push(pending.other());
            }
        }
        let (_, missing_set) = store.reachable_present(&roots, Some(&objects))?;
        let missing: Vec<String> = missing_set
            .iter()
            .map(speedrun_core::ObjectId::to_hex)
            .collect();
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

    pub(crate) fn gc(&self, store: &mut FsStore) -> Result<()> {
        let mut roots: Vec<speedrun_core::ObjectId> = Vec::new();
        for name in self.workspace_names() {
            if let Some(head) = self.workspace_head(&name)? {
                roots.push(head);
            }
        }
        for (_, _, tree) in self.artifact_trees() {
            roots.push(tree);
        }
        // A store that mirrors git keeps every git ref (tags included).
        roots.extend(crate::mirror::Mirror::new(self.common()).roots()?);
        let keep = store.reachable_multi(&roots)?;
        // Grace period: an unreachable object younger than a day might
        // belong to a put/checkout on another machine whose ref has not
        // replicated here yet. Deleting it would strand that ref.
        let mut removed = 0usize;
        let mut bytes = 0u64;
        let mut skipped_recent = 0usize;
        for id in store.scan_objects() {
            if !keep.contains(&id) {
                let path = store.path_for(&id);
                let md = std::fs::metadata(&path).ok();
                let recent = md
                    .as_ref()
                    .and_then(|m| m.modified().ok())
                    .is_some_and(|mtime| mtime.elapsed().is_ok_and(|d| d.as_secs() < 86_400));
                if recent {
                    skipped_recent += 1;
                    continue;
                }
                bytes += md.map_or(0, |m| m.len());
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
}
