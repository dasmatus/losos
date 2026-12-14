//! One path's three versions merged: modes, kinds and file bytes.

use super::*;
use crate::diff::is_binary;
use crate::error::Result;
use crate::object::{Object, MODE_DIR, MODE_GITLINK, MODE_SYMLINK};
use crate::store::{blob_bytes, blob_chunks, blob_from_data, Store};
use crate::ObjectId;
use alloc::{string::String, vec::Vec};

pub(crate) fn merge_entry<S: Store>(
    store: &mut S,
    path: &str,
    base: Option<(u32, ObjectId)>,
    ours: Option<(u32, ObjectId)>,
    theirs: Option<(u32, ObjectId)>,
) -> core::result::Result<Option<(u32, ObjectId)>, String> {
    let (Some((omode, oid)), Some((tmode, tid))) = (ours, theirs) else {
        return Err(format!(
            "{path}: deleted on one side and modified on the other"
        ));
    };
    if omode == MODE_SYMLINK
        || tmode == MODE_SYMLINK
        || omode == MODE_DIR
        || tmode == MODE_DIR
        || omode == MODE_GITLINK
        || tmode == MODE_GITLINK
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
    let merged = merge_blob(store, bid, oid, tid)
        .map_err(|e| format!("{path}: {e}"))?
        .ok_or_else(|| format!("{path}: overlapping edits"))?;
    Ok(Some((mode, merged)))
}

/// Merge one contested blob: chunk sequence first, then lines.
pub(crate) fn merge_blob<S: Store>(
    store: &mut S,
    base: ObjectId,
    ours: ObjectId,
    theirs: ObjectId,
) -> Result<Option<ObjectId>> {
    let (bc, oc, tc) = (
        blob_chunks(store, &base)?,
        blob_chunks(store, &ours)?,
        blob_chunks(store, &theirs)?,
    );
    if let Some(merged) = seq_merge(&bc, &oc, &tc) {
        return Ok(Some(store.put(&Object::Blob(merged))?));
    }
    let (bb, ob, tb) = (
        blob_bytes(store, &base)?,
        blob_bytes(store, &ours)?,
        blob_bytes(store, &theirs)?,
    );
    if is_binary(&bb) || is_binary(&ob) || is_binary(&tb) {
        return Ok(None);
    }
    let (bl, ol, tl): (Lines<'_>, Lines<'_>, Lines<'_>) = (
        bb.split_inclusive(|b| *b == b'\n').collect(),
        ob.split_inclusive(|b| *b == b'\n').collect(),
        tb.split_inclusive(|b| *b == b'\n').collect(),
    );
    let Some(lines) = seq_merge(&bl, &ol, &tl) else {
        return Ok(None);
    };
    let mut bytes = Vec::new();
    for l in lines {
        bytes.extend_from_slice(l);
    }
    Ok(Some(blob_from_data(store, &bytes)?))
}
