//! What a spreadsheet file may be at most.

/// The bounds of one workbook read.
#[derive(Clone, Copy, Debug)]
pub enum ExcelLimit {
    /// The largest spreadsheet file accepted, in bytes.
    File = 64 * 1024 * 1024,
    /// Sheets read from one workbook.
    Sheets = 64,
    /// Rows read from one sheet.
    Rows = 50_000,
    /// Columns read from one sheet.
    Cols = 256,
}

impl ExcelLimit {
    /// The bound as a length.
    #[must_use]
    pub fn count(self) -> usize {
        self as usize
    }
}
