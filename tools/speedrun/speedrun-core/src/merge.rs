use alloc::{
    string::{String, ToString},
    vec::Vec,
};

use crate::diff::is_binary;
use crate::error::Result;
use crate::object::{Object, TreeEntry, MODE_DIR, MODE_GITLINK, MODE_SYMLINK};
use crate::store::{blob_bytes, blob_chunks, blob_from_data, tree_entries, Store};
use crate::ObjectId;

type Lines<'a> = Vec<&'a [u8]>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeConflict {
    pub path: String,
    pub reason: String,
}

pub struct MergeOutcome {
    pub tree: ObjectId,
    pub conflicts: Vec<MergeConflict>,
}

/// Three-way merge of two snapshots against their common ancestor.
///
/// The honest version of "no conflicts": an edit is only a conflict
/// when both sides changed the same content in incompatible ways.
/// Everything else merges by construction —
/// * a path changed on one side only takes that side;
/// * identical changes on both sides are taken once;
/// * a blob both sides edited merges at chunk granularity first
///   (disjoint chunk edits never touch), then at line granularity;
/// * only overlapping chunk-and-line edits, delete-versus-modify and
///   type changes are conflicts, and each is reported by path with
///   the surviving side left in the tree so the worktree stays usable.
pub fn merge_trees<S: Store>(
    store: &mut S,
    base: Option<ObjectId>,
    ours: ObjectId,
    theirs: ObjectId,
) -> Result<MergeOutcome> {
    let mut conflicts = Vec::new();
    let chosen = merge_rec(
        store,
        base.map(|id| (MODE_DIR, id)),
        Some((MODE_DIR, ours)),
        Some((MODE_DIR, theirs)),
        "",
        &mut conflicts,
    )?;
    let tree = match chosen {
        Some((_, id)) => id,
        None => {
            let empty = Object::Tree(Vec::new());
            let id = empty.id();
            store.put_known(id, &empty)?;
            id
        }
    };
    Ok(MergeOutcome { tree, conflicts })
}

type Entry = (u32, ObjectId);

/// Recursive three-way merge with equal-subtree pruning: an
/// unchanged (or identically changed) directory is accepted by id
/// without reading it, so a merge touches only directories on
/// contested paths — the flatten-everything shape re-read and
/// rebuilt all three trees even for a one-line conflict.
fn merge_rec<S: Store>(
    store: &mut S,
    base: Option<Entry>,
    ours: Option<Entry>,
    theirs: Option<Entry>,
    path: &str,
    conflicts: &mut Vec<MergeConflict>,
) -> Result<Option<Entry>> {
    if ours == theirs {
        return Ok(ours);
    }
    if base == ours {
        return Ok(theirs);
    }
    if base == theirs {
        return Ok(ours);
    }
    let all_dirs = [base, ours, theirs]
        .iter()
        .all(|e| e.is_none() || e.map(|x| x.0) == Some(MODE_DIR));
    if all_dirs {
        let mut entries_of = |e: &Option<Entry>| -> Result<Vec<TreeEntry>> {
            match e {
                Some((_, id)) => tree_entries(store, id),
                None => Ok(Vec::new()),
            }
        };
        let (be, oe, te) = (entries_of(&base)?, entries_of(&ours)?, entries_of(&theirs)?);
        let mut out: Vec<TreeEntry> = Vec::new();
        let (mut i, mut j, mut k) = (0usize, 0usize, 0usize);
        while i < be.len() || j < oe.len() || k < te.len() {
            let name: &str = [be.get(i), oe.get(j), te.get(k)]
                .iter()
                .flatten()
                .map(|e| e.name.as_str())
                .min()
                .unwrap();
            let take = |list: &[TreeEntry], idx: &mut usize| -> Option<Entry> {
                match list.get(*idx) {
                    Some(e) if e.name == name => {
                        *idx += 1;
                        Some((e.mode, e.id))
                    }
                    _ => None,
                }
            };
            let (b, o, t) = (take(&be, &mut i), take(&oe, &mut j), take(&te, &mut k));
            let child_path = if path.is_empty() {
                name.to_string()
            } else {
                alloc::format!("{path}/{name}")
            };
            if let Some((mode, id)) = merge_rec(store, b, o, t, &child_path, conflicts)? {
                out.push(TreeEntry {
                    name: name.to_string(),
                    mode,
                    id,
                });
            }
        }
        if out.is_empty() {
            return Ok(None);
        }
        if out == oe {
            return Ok(ours);
        }
        if out == te {
            return Ok(theirs);
        }
        let tree = Object::Tree(out);
        let id = tree.id();
        store.put_known(id, &tree)?;
        return Ok(Some((MODE_DIR, id)));
    }
    match merge_entry(store, path, base, ours, theirs) {
        Ok(entry) => Ok(entry),
        Err(reason) => {
            conflicts.push(MergeConflict {
                path: path.to_string(),
                reason,
            });
            // Keep the modified side (ours if present) so no work
            // is lost while the conflict is reported.
            Ok(ours.or(theirs))
        }
    }
}

fn merge_entry<S: Store>(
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
fn merge_blob<S: Store>(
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

/// Three-way line merge that marks what it cannot merge instead of
/// refusing: the text a conflicted file is left as in the worktree.
///
/// Disjoint edits apply as in [`merge_trees`]; each run of edits
/// where both sides touched the same lines becomes one
/// `<<<<<<< ours` / `=======` / `>>>>>>> theirs` block holding each
/// side's version of that run. `None` for binary content or a middle
/// too large to diff, where the caller keeps one side whole.
pub fn merge_text_with_markers(
    base: &[u8],
    ours: &[u8],
    theirs: &[u8],
    ours_label: &str,
    theirs_label: &str,
) -> Option<Vec<u8>> {
    if is_binary(base) || is_binary(ours) || is_binary(theirs) {
        return None;
    }
    let bl: Lines<'_> = base.split_inclusive(|b| *b == b'\n').collect();
    let ol: Lines<'_> = ours.split_inclusive(|b| *b == b'\n').collect();
    let tl: Lines<'_> = theirs.split_inclusive(|b| *b == b'\n').collect();
    let o_edits = edits(&bl, &ol)?;
    let t_edits: Vec<Edit<&[u8]>> = edits(&bl, &tl)?
        .into_iter()
        .filter(|te| !o_edits.iter().any(|oe| same_edit(oe, te)))
        .collect();
    // (edit, from ours), in base order.
    let mut all: Vec<(Edit<&[u8]>, bool)> = o_edits.into_iter().map(|e| (e, true)).collect();
    all.extend(t_edits.into_iter().map(|e| (e, false)));
    all.sort_by_key(|(e, _)| (e.start, e.end));

    let mut out: Vec<u8> = Vec::new();
    let mut idx = 0usize;
    let mut i = 0usize;
    while i < all.len() {
        // Grow a cluster while the next edit overlaps any edit in it.
        let mut j = i + 1;
        while j < all.len() && all[i..j].iter().any(|(e, _)| overlaps(e, &all[j].0)) {
            j += 1;
        }
        let cluster = &all[i..j];
        let start = cluster.iter().map(|(e, _)| e.start).min().unwrap_or(idx);
        let end = cluster.iter().map(|(e, _)| e.end).max().unwrap_or(idx);
        for line in &bl[idx..start] {
            out.extend_from_slice(line);
        }
        let both = cluster.iter().any(|(_, o)| *o) && cluster.iter().any(|(_, o)| !*o);
        if both {
            let side = |want: bool| -> Vec<u8> {
                let mut text = Vec::new();
                let mut at = start;
                for (e, _) in cluster.iter().filter(|(_, o)| *o == want) {
                    for line in &bl[at..e.start] {
                        text.extend_from_slice(line);
                    }
                    for line in &e.repl {
                        text.extend_from_slice(line);
                    }
                    at = e.end;
                }
                for line in &bl[at..end] {
                    text.extend_from_slice(line);
                }
                if text.last().is_some_and(|b| *b != b'\n') {
                    text.push(b'\n');
                }
                text
            };
            out.extend_from_slice(b"<<<<<<< ");
            out.extend_from_slice(ours_label.as_bytes());
            out.push(b'\n');
            out.extend_from_slice(&side(true));
            out.extend_from_slice(b"=======\n");
            out.extend_from_slice(&side(false));
            out.extend_from_slice(b">>>>>>> ");
            out.extend_from_slice(theirs_label.as_bytes());
            out.push(b'\n');
        } else {
            for (e, _) in cluster {
                for line in &e.repl {
                    out.extend_from_slice(line);
                }
            }
        }
        idx = end;
        i = j;
    }
    for line in &bl[idx..] {
        out.extend_from_slice(line);
    }
    Some(out)
}

/// Whether `text` still holds a conflict marker line written by
/// [`merge_text_with_markers`].
pub fn has_conflict_markers(text: &[u8]) -> bool {
    text.split(|b| *b == b'\n').any(|line| {
        line.starts_with(b"<<<<<<< ") || line.starts_with(b">>>>>>> ") || line == b"======="
    })
}

#[derive(Clone)]
struct Edit<T> {
    start: usize,
    end: usize,
    repl: Vec<T>,
}

/// Three-way sequence merge. Returns `None` exactly when both sides
/// edited overlapping ranges differently. Identical edits are
/// applied once. Common prefix/suffix are trimmed before the LCS, so
/// the quadratic step only covers the region that changed on each
/// side; a guard refuses absurd middles instead of allocating a
/// giant DP table (the caller then reports a conflict, never a hang).
fn seq_merge<T: PartialEq + Clone>(base: &[T], ours: &[T], theirs: &[T]) -> Option<Vec<T>> {
    let o_edits = edits(base, ours)?;
    let t_edits = edits(base, theirs)?;
    let t_edits: Vec<Edit<T>> = t_edits
        .into_iter()
        .filter(|te| !o_edits.iter().any(|oe| same_edit(oe, te)))
        .collect();
    for oe in &o_edits {
        for te in &t_edits {
            if overlaps(oe, te) {
                return None;
            }
        }
    }
    let mut all: Vec<Edit<T>> = o_edits;
    all.extend(t_edits);
    all.sort_by_key(|e| (e.start, e.end));
    let mut out: Vec<T> = Vec::new();
    let mut idx = 0usize;
    for e in all {
        out.extend_from_slice(&base[idx..e.start]);
        out.extend_from_slice(&e.repl);
        idx = e.end;
    }
    out.extend_from_slice(&base[idx..]);
    Some(out)
}

fn same_edit<T: PartialEq>(a: &Edit<T>, b: &Edit<T>) -> bool {
    a.start == b.start && a.end == b.end && a.repl == b.repl
}

fn overlaps<T>(a: &Edit<T>, b: &Edit<T>) -> bool {
    let (a_ins, b_ins) = (a.start == a.end, b.start == b.end);
    if a_ins && b_ins {
        a.start == b.start
    } else if a_ins {
        a.start > b.start && a.start < b.end
    } else if b_ins {
        b.start > a.start && b.start < a.end
    } else {
        a.start < b.end && b.start < a.end
    }
}

const MAX_DP_CELLS: usize = 4_000_000;

fn edits<T: PartialEq + Clone>(base: &[T], target: &[T]) -> Option<Vec<Edit<T>>> {
    let mut pre = 0;
    while pre < base.len() && pre < target.len() && base[pre] == target[pre] {
        pre += 1;
    }
    let (mut b_end, mut t_end) = (base.len(), target.len());
    while b_end > pre && t_end > pre && base[b_end - 1] == target[t_end - 1] {
        b_end -= 1;
        t_end -= 1;
    }
    let mid_b = &base[pre..b_end];
    let mid_t = &target[pre..t_end];
    if mid_b.is_empty() && mid_t.is_empty() {
        return Some(Vec::new());
    }
    if mid_b.len().saturating_mul(mid_t.len()) > MAX_DP_CELLS {
        return None;
    }
    let pairs = crate::diff::lcs_pairs(mid_b, mid_t);
    let mut out = Vec::new();
    let (mut bi, mut ti) = (0usize, 0usize);
    let push_seg = |out: &mut Vec<Edit<T>>, bi: usize, ti: usize, mei: usize, mej: usize| {
        if mei > bi || mej > ti {
            out.push(Edit {
                start: pre + bi,
                end: pre + mei,
                repl: mid_t[ti..mej].to_vec(),
            });
        }
    };
    for (mi, mj) in pairs {
        push_seg(&mut out, bi, ti, mi, mj);
        bi = mi + 1;
        ti = mj + 1;
    }
    push_seg(&mut out, bi, ti, mid_b.len(), mid_t.len());
    Some(out)
}
