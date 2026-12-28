//! Text edits that turn one version of a file into another. Replacing the
//! whole text would make every cursor jump and land a concurrent keystroke
//! in deleted text, so only the lines a diff finds changed are deleted and
//! inserted. Positions are UTF-16 code units, the unit Yjs counts text in.

use alloc::string::String;
use alloc::vec::Vec;
use similar::{DiffOp, TextDiff};

/// One edit, in the old text's positions.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, build)]
pub struct Edit {
    /// Where, in UTF-16 code units.
    at: u32,
    /// How many code units to delete there.
    delete: u32,
    /// What to insert after deleting.
    insert: String,
}

impl Edit {
    fn utf16(text: &str) -> u32 {
        u32::try_from(text.encode_utf16().count()).unwrap_or(u32::MAX)
    }

    /// The edits a line diff comes to, in ascending order. Apply them last
    /// first, so each one's position is still valid. The caller makes the
    /// diff, because how long it may take is measured with a clock.
    #[must_use]
    pub fn of(diff: &TextDiff<'_, '_, str>) -> Vec<Edit> {
        let new_lines: Vec<&str> = diff.iter_new_slices().collect();
        let mut starts = Vec::with_capacity(diff.old_len() + 1);
        let mut at = 0u32;
        for line in diff.iter_old_slices() {
            starts.push(at);
            at += Self::utf16(line);
        }
        starts.push(at);

        let mut out = Vec::new();
        for op in diff.ops() {
            let (old_range, new_range) = match *op {
                DiffOp::Equal { .. } => continue,
                _ => (op.old_range(), op.new_range()),
            };
            let from = starts[old_range.start];
            let to = starts[old_range.end];
            let insert: String = new_lines[new_range].concat();
            out.push(Edit {
                at: from,
                delete: to - from,
                insert,
            });
        }
        out
    }
}
