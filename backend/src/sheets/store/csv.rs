//! A sheet of the store as CSV.

use super::{Field, Store};
use losos_workbook_core::csv::Csv;

#[cfg(test)]
mod tests;

impl Store {
    /// A plain CSV view of the same grid, with human column names. Text that
    /// starts like a formula is written behind an apostrophe; numbers and
    /// booleans are written as they are.
    /// # Errors
    /// A workbook, sheet or row that is not there, or a database error.
    pub fn csv(&self, sheet: &str) -> Result<String, String> {
        let fields = self.fields(sheet)?;
        let shown: Vec<_> = fields.iter().map(Field::shown).collect();
        Ok(Csv::of(&shown, &self.rows(sheet)?))
    }
}
