//! What one import may hold in memory, whichever Excel format it reads.

use super::limits::ExcelLimit;
use alloc::string::{String, ToString};
use serde_json::Value;

/// The bounds of one import, for a box with 4 GiB of memory.
enum ImportLimit {
    /// Cells in all sheets together, as many as an export writes.
    Cells = 2_000_000,
    /// Text of cells and formulas together, repeats of a shared string too.
    Text = 128 * 1024 * 1024,
    /// Everything unpacked out of the file.
    Unpacked = 256 * 1024 * 1024,
}

/// How much more the import may hold; each thing is charged before it is kept.
#[derive(losos_fields::Fields)]
#[fields(get, with)]
pub struct Budget {
    cells: usize,
    text: usize,
    unpacked: u64,
}

impl Default for Budget {
    fn default() -> Self {
        Self {
            cells: ImportLimit::Cells as usize,
            text: ImportLimit::Text as usize,
            unpacked: ImportLimit::Unpacked as u64,
        }
    }
}

impl Budget {
    /// Charges one cell.
    /// # Errors
    /// When the import holds too many cells.
    pub fn cell(&mut self) -> Result<(), String> {
        self.cells = self
            .cells
            .checked_sub(1)
            .ok_or_else(|| "the workbook has too many cells".to_string())?;
        Ok(())
    }

    /// Charges a text and only then copies it.
    /// # Errors
    /// When the import holds too much text.
    pub fn copy(&mut self, text: &str) -> Result<String, String> {
        self.text = self
            .text
            .checked_sub(text.len())
            .ok_or_else(|| "the workbook's cells hold too much text".to_string())?;
        Ok(text.to_string())
    }

    /// Charges a cell's value and only then copies it.
    /// # Errors
    /// When the import holds too much text.
    pub fn copy_value(&mut self, value: &Value) -> Result<Value, String> {
        match value {
            Value::String(text) => self.copy(text).map(Value::String),
            other => Ok(other.clone()),
        }
    }

    /// The most bytes the next member may unpack to.
    #[must_use]
    pub fn most_unpacked(&self) -> u64 {
        self.unpacked.min(ExcelLimit::File as u64)
    }

    /// Charges what a member unpacked to.
    /// # Errors
    /// When it is more than [`Budget::most_unpacked`].
    pub fn charge_unpacked(&mut self, size: u64) -> Result<(), String> {
        if size > self.most_unpacked() {
            return Err("the spreadsheet unpacks to too much".to_string());
        }
        self.unpacked -= size;
        Ok(())
    }
}
