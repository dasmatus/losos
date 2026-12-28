//! The sheets a workbook stream lists.

use super::super::imported::Imported;
use super::super::limits::ExcelLimit;
use super::Biff;
use alloc::format;
use alloc::vec::Vec;

impl Biff<'_> {
    /// Each grid as a sheet: its first row the headers.
    pub(super) fn sheets(self) -> Vec<Imported> {
        let Biff {
            names, mut grids, ..
        } = self;
        grids.truncate(ExcelLimit::Sheets.count());
        let mut out = Vec::new();
        for (index, grid) in grids.into_iter().enumerate() {
            let name = names
                .get(index)
                .cloned()
                .unwrap_or_else(|| format!("Sheet {}", index + 1));
            out.push(Imported::from_grid(name, grid));
        }
        out
    }
}
