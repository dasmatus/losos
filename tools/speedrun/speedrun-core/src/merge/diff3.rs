//! The edit scripts behind the text merge: base-to-side edits and
//! their non-overlapping combination.

use alloc::vec::Vec;

#[derive(Clone)]
pub(crate) struct Edit<T> {
    pub(crate) start: usize,
    pub(crate) end: usize,
    pub(crate) repl: Vec<T>,
}

/// Three-way sequence merge. Returns `None` exactly when both sides
/// edited overlapping ranges differently. Identical edits are
/// applied once. Common prefix/suffix are trimmed before the LCS, so
/// the quadratic step only covers the region that changed on each
/// side; a guard refuses absurd middles instead of allocating a
/// giant DP table (the caller then reports a conflict, never a hang).
pub(crate) fn seq_merge<T: PartialEq + Clone>(
    base: &[T],
    ours: &[T],
    theirs: &[T],
) -> Option<Vec<T>> {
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

pub(crate) fn same_edit<T: PartialEq>(a: &Edit<T>, b: &Edit<T>) -> bool {
    a.start == b.start && a.end == b.end && a.repl == b.repl
}

pub(crate) fn overlaps<T>(a: &Edit<T>, b: &Edit<T>) -> bool {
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

pub(crate) const MAX_DP_CELLS: usize = 4_000_000;

pub(crate) fn edits<T: PartialEq + Clone>(base: &[T], target: &[T]) -> Option<Vec<Edit<T>>> {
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
