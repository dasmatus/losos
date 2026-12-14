//! Line-level three-way merge of text, with conflict markers.

use super::*;
use crate::diff::is_binary;
use alloc::vec::Vec;

pub(crate) type Lines<'a> = Vec<&'a [u8]>;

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
