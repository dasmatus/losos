//! The notes an import leaves, the first ones in full and the rest counted.

use super::{col_name, ImportNote};

/// How many notes one import may leave.
pub(super) enum NoteLimit {
    Kept = 1000,
}

/// The notes so far, and how many more there were.
#[derive(Default)]
pub(super) struct Notes {
    kept: Vec<ImportNote>,
    left_out: usize,
}

impl Notes {
    pub(super) fn sheet(&mut self, sheet: &str, message: &str) {
        self.push(sheet, None, message);
    }

    /// A note on the cell in `col`, counted from 0, and `row`, as Excel counts.
    pub(super) fn cell(&mut self, sheet: &str, (col, row): (usize, u64), message: &str) {
        self.push(sheet, Some((col, row)), message);
    }

    fn push(&mut self, sheet: &str, cell: Option<(usize, u64)>, message: &str) {
        if self.kept.len() >= NoteLimit::Kept as usize {
            self.left_out += 1;
            return;
        }
        self.kept.push(ImportNote {
            sheet: sheet.to_string(),
            cell: cell.map(|(col, row)| format!("{}{row}", col_name(col))),
            message: message.to_string(),
        });
    }

    /// The notes to show, the last one saying how many were left out.
    pub(super) fn into_list(mut self) -> Vec<ImportNote> {
        if let (true, Some(last)) = (self.left_out > 0, self.kept.last()) {
            self.kept.push(ImportNote {
                sheet: last.sheet.clone(),
                cell: None,
                message: format!("{} more notes were left out", self.left_out),
            });
        }
        self.kept
    }
}
