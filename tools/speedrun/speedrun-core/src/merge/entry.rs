//! One path's three versions merged: modes, kinds and file bytes.

use super::{Binary, Diff3, Lines, Objects};
use crate::error::Result;
use crate::object::{Mode, Object};
use crate::store::Store;
use crate::ObjectId;
use alloc::{string::String, vec::Vec};

pub(crate) trait MergeEntries: Store + Sized {
    fn merge_entry(
        &mut self,
        path: &str,
        base: Option<(Mode, ObjectId)>,
        ours: Option<(Mode, ObjectId)>,
        theirs: Option<(Mode, ObjectId)>,
    ) -> core::result::Result<Option<(Mode, ObjectId)>, String> {
        let (Some((omode, oid)), Some((tmode, tid))) = (ours, theirs) else {
            return Err(format!(
                "{path}: deleted on one side and modified on the other"
            ));
        };
        if omode == Mode::Symlink
            || tmode == Mode::Symlink
            || omode == Mode::Dir
            || tmode == Mode::Dir
            || omode == Mode::Gitlink
            || tmode == Mode::Gitlink
        {
            return Err(format!("{path}: both sides changed it differently"));
        }
        let Some((_, bid)) = base else {
            return Err(format!(
                "{path}: added independently on both sides with different content"
            ));
        };
        // Resolve the mode before touching blob bytes: a mode conflict
        // (or a mode-only change on identical content) must not pay
        // for a merge whose result would be thrown away.
        let mode = if omode == tmode {
            omode
        } else if base.map(|b| b.0) == Some(omode) {
            tmode
        } else if base.map(|b| b.0) == Some(tmode) {
            omode
        } else {
            return Err(format!("{path}: both sides changed the mode"));
        };
        if oid == tid {
            return Ok(Some((mode, oid)));
        }
        let merged = self
            .merge_blob(bid, oid, tid)
            .map_err(|e| format!("{path}: {e}"))?
            .ok_or_else(|| format!("{path}: overlapping edits"))?;
        Ok(Some((mode, merged)))
    }

    /// Merge one contested blob: chunk sequence first, then lines.
    fn merge_blob(
        &mut self,
        base: ObjectId,
        ours: ObjectId,
        theirs: ObjectId,
    ) -> Result<Option<ObjectId>> {
        let (bc, oc, tc) = (
            self.blob_chunks(&base)?,
            self.blob_chunks(&ours)?,
            self.blob_chunks(&theirs)?,
        );
        if let Some(merged) = bc.merge3(&oc, &tc) {
            return Ok(Some(self.put(&Object::Blob(merged))?));
        }
        let (bb, ob, tb) = (
            self.blob_bytes(&base)?,
            self.blob_bytes(&ours)?,
            self.blob_bytes(&theirs)?,
        );
        if bb.is_binary() || ob.is_binary() || tb.is_binary() {
            return Ok(None);
        }
        let (bl, ol, tl): (Lines<'_>, Lines<'_>, Lines<'_>) = (
            bb.split_inclusive(|b| *b == b'\n').collect(),
            ob.split_inclusive(|b| *b == b'\n').collect(),
            tb.split_inclusive(|b| *b == b'\n').collect(),
        );
        let Some(lines) = bl.merge3(&ol, &tl) else {
            return Ok(None);
        };
        let mut bytes = Vec::new();
        for l in lines {
            bytes.extend_from_slice(l);
        }
        Ok(Some(self.blob_from_data(&bytes)?))
    }
}

impl<S: Store> MergeEntries for S {}
