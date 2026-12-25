//! The edit scripts behind the text merge: base-to-side edits and
//! their non-overlapping combination.

use crate::diff::Lcs;
use alloc::vec::Vec;

#[derive(Clone, losos_fields::Fields)]
#[fields(get)]
pub(crate) struct Edit<T> {
    start: usize,
    end: usize,
    repl: Vec<T>,
}

impl<T: PartialEq> Edit<T> {
    /// The same range replaced by the same content.
    pub(crate) fn same_as(&self, other: &Self) -> bool {
        self.start == other.start && self.end == other.end && self.repl == other.repl
    }
}

impl<T> Edit<T> {
    /// Whether the two edits touch the same stretch of the base.
    pub(crate) fn overlaps(&self, other: &Self) -> bool {
        let (a, b) = (self, other);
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
}

/// The largest LCS table a merge builds before calling it a conflict.
#[derive(Clone, Copy)]
pub(crate) enum DpLimit {
    Cells = 4_000_000,
}

/// Three-way merges of sequences, the base being `self`.
pub(crate) trait Diff3<T> {
    /// Merge both sides onto the base: `None` exactly when they edited
    /// overlapping ranges differently. Identical edits apply once, and
    /// a middle too large for the LCS table is a conflict, never a hang.
    fn merge3(&self, ours: &[T], theirs: &[T]) -> Option<Vec<T>>;
    /// The edits that turn the base into `target`, `None` past [`DpLimit`].
    fn edits_to(&self, target: &[T]) -> Option<Vec<Edit<T>>>;
}

impl<T: PartialEq + Clone> Diff3<T> for [T] {
    fn merge3(&self, ours: &[T], theirs: &[T]) -> Option<Vec<T>> {
        let o_edits = self.edits_to(ours)?;
        let t_edits = self.edits_to(theirs)?;
        let t_edits: Vec<Edit<T>> = t_edits
            .into_iter()
            .filter(|te| !o_edits.iter().any(|oe| oe.same_as(te)))
            .collect();
        for oe in &o_edits {
            for te in &t_edits {
                if oe.overlaps(te) {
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
            out.extend_from_slice(&self[idx..e.start]);
            out.extend_from_slice(&e.repl);
            idx = e.end;
        }
        out.extend_from_slice(&self[idx..]);
        Some(out)
    }

    fn edits_to(&self, target: &[T]) -> Option<Vec<Edit<T>>> {
        let mut pre = 0;
        while pre < self.len() && pre < target.len() && self[pre] == target[pre] {
            pre += 1;
        }
        let (mut b_end, mut t_end) = (self.len(), target.len());
        while b_end > pre && t_end > pre && self[b_end - 1] == target[t_end - 1] {
            b_end -= 1;
            t_end -= 1;
        }
        let mid_b = &self[pre..b_end];
        let mid_t = &target[pre..t_end];
        if mid_b.is_empty() && mid_t.is_empty() {
            return Some(Vec::new());
        }
        if mid_b.len().saturating_mul(mid_t.len()) > DpLimit::Cells as usize {
            return None;
        }
        let pairs = mid_b.lcs_pairs(mid_t);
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
}
