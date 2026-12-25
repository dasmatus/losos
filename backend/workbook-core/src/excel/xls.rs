//! An `.xls` whole: the OLE2 file, then the records in it.

use super::biff::Biff;
use super::budget::Budget;
use super::imported::Imported;
use super::notes::Notes;
use super::ole::Ole;
use alloc::string::String;
use alloc::vec::Vec;

/// The reader of an `.xls` workbook.
pub struct Xls;

impl Xls {
    /// # Errors
    /// When the file is not a workbook, or holds more than `budget`.
    pub fn parse(bytes: &[u8], budget: &mut Budget) -> Result<(Vec<Imported>, Notes), String> {
        let stream = Ole::workbook(bytes)?;
        let sheets = Biff::parse(&stream, budget)?;
        let mut notes = Notes::default();
        // Notes are produced while reading records; keep them on the first
        // sheet so the owner sees why a cached value is there.
        for sheet in &sheets {
            notes.sheet(
                sheet.name(),
                ".xls formulas were imported as cached values; save as .xlsx to translate them",
            );
        }
        Ok((sheets, notes))
    }
}
