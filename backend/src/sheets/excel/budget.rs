//! What one import may hold in memory, whichever Excel format it reads.

use super::MAX_EXCEL;
use serde_json::Value;
use std::io::Read;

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
pub(super) struct Budget {
    pub(super) cells: usize,
    pub(super) text: usize,
    pub(super) unpacked: u64,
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
    pub(super) fn cell(&mut self) -> Result<(), String> {
        self.cells = self
            .cells
            .checked_sub(1)
            .ok_or_else(|| "the workbook has too many cells".to_string())?;
        Ok(())
    }

    /// Charges a text and only then copies it.
    pub(super) fn copy(&mut self, text: &str) -> Result<String, String> {
        self.text = self
            .text
            .checked_sub(text.len())
            .ok_or_else(|| "the workbook's cells hold too much text".to_string())?;
        Ok(text.to_string())
    }

    /// Charges a cell's value and only then copies it.
    pub(super) fn copy_value(&mut self, value: &Value) -> Result<Value, String> {
        match value {
            Value::String(text) => self.copy(text).map(Value::String),
            other => Ok(other.clone()),
        }
    }

    /// Unpacks one member, stopping at the bound whatever its header claims.
    pub(super) fn unpack(&mut self, member: impl Read) -> Result<Vec<u8>, String> {
        let most = self.unpacked.min(MAX_EXCEL);
        let mut out = Vec::new();
        member
            .take(most + 1)
            .read_to_end(&mut out)
            .map_err(|e| e.to_string())?;
        let size = out.len() as u64;
        if size > most {
            return Err("the spreadsheet unpacks to too much".to_string());
        }
        self.unpacked -= size;
        Ok(out)
    }
}
