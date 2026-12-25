//! Line-level three-way merge of text, with conflict markers.

use super::{Binary, Diff3, Edit};
use alloc::vec::Vec;

pub(crate) type Lines<'a> = Vec<&'a [u8]>;

pub trait TextMerge {
    /// Three-way line merge that marks what it cannot merge: disjoint edits
    /// apply, and each run both sides touched becomes one `<<<<<<< ours` /
    /// `=======` / `>>>>>>> theirs` block. `None` for binary content or a
    /// middle too large to diff; the caller then keeps one side whole.
    fn merge_text_with_markers(
        &self,
        ours: &[u8],
        theirs: &[u8],
        ours_label: &str,
        theirs_label: &str,
    ) -> Option<Vec<u8>>;

    /// Whether `text` still holds a conflict marker line written by
    /// [`merge_text_with_markers`].
    fn has_conflict_markers(&self) -> bool;
}

impl TextMerge for [u8] {
    fn merge_text_with_markers(
        &self,
        ours: &[u8],
        theirs: &[u8],
        ours_label: &str,
        theirs_label: &str,
    ) -> Option<Vec<u8>> {
        if self.is_binary() || ours.is_binary() || theirs.is_binary() {
            return None;
        }
        let bl: Lines<'_> = self.split_inclusive(|b| *b == b'\n').collect();
        let ol: Lines<'_> = ours.split_inclusive(|b| *b == b'\n').collect();
        let tl: Lines<'_> = theirs.split_inclusive(|b| *b == b'\n').collect();
        let o_edits = bl.edits_to(&ol)?;
        let t_edits: Vec<Edit<&[u8]>> = bl
            .edits_to(&tl)?
            .into_iter()
            .filter(|te| !o_edits.iter().any(|oe| oe.same_as(te)))
            .collect();
        // (edit, from ours), in base order.
        let mut all: Vec<(Edit<&[u8]>, bool)> = o_edits.into_iter().map(|e| (e, true)).collect();
        all.extend(t_edits.into_iter().map(|e| (e, false)));
        all.sort_by_key(|(e, _)| (e.start(), e.end()));

        let mut out: Vec<u8> = Vec::new();
        let mut idx = 0usize;
        let mut i = 0usize;
        while i < all.len() {
            // Grow a cluster while the next edit overlaps any edit in it.
            let mut j = i + 1;
            while j < all.len() && all[i..j].iter().any(|(e, _)| e.overlaps(&all[j].0)) {
                j += 1;
            }
            let cluster = &all[i..j];
            let start = cluster.iter().map(|(e, _)| e.start()).min().unwrap_or(idx);
            let end = cluster.iter().map(|(e, _)| e.end()).max().unwrap_or(idx);
            for line in &bl[idx..start] {
                out.extend_from_slice(line);
            }
            let both = cluster.iter().any(|(_, o)| *o) && cluster.iter().any(|(_, o)| !*o);
            if both {
                let side = |want: bool| -> Vec<u8> {
                    let mut text = Vec::new();
                    let mut at = start;
                    for (e, _) in cluster.iter().filter(|(_, o)| *o == want) {
                        for line in &bl[at..e.start()] {
                            text.extend_from_slice(line);
                        }
                        for line in e.repl() {
                            text.extend_from_slice(line);
                        }
                        at = e.end();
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
                    for line in e.repl() {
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

    fn has_conflict_markers(&self) -> bool {
        self.split(|b| *b == b'\n').any(|line| {
            line.starts_with(b"<<<<<<< ") || line.starts_with(b">>>>>>> ") || line == b"======="
        })
    }
}
