//! The frozen rows and columns of a sheet.

use super::{table, Store};
use losos_db::{params, OptionalExtension as _};
use serde_json::json;
use serde_json::Value;

impl Store {
    pub(super) fn frozen_flag(&self, sheet: &str, axis: &str) -> Result<bool, String> {
        let value: Option<String> = self
            .conn
            .query_row(
                "SELECT value FROM sheets_meta WHERE key = ?1",
                params![format!("frozen:{sheet}:{axis}")],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        Ok(value.as_deref() == Some("1"))
    }

    /// # Errors
    /// A workbook, sheet or row that is not there, or a database error.
    pub fn frozen(&self, sheet: &str) -> Result<(bool, bool), String> {
        let _ = table(sheet)?;
        Ok((
            self.frozen_flag(sheet, "row")?,
            self.frozen_flag(sheet, "column")?,
        ))
    }

    /// # Errors
    /// A workbook, sheet or row that is not there, or a database error.
    pub fn set_frozen(
        &mut self,
        sheet: &str,
        row: Option<bool>,
        column: Option<bool>,
    ) -> Result<Value, String> {
        let _ = table(sheet)?;
        self.sheet_exists(sheet)?;
        let tx = self.change()?;
        for (axis, value) in [("row", row), ("column", column)] {
            if let Some(on) = value {
                tx.execute(
                    "INSERT INTO sheets_meta (key, value) VALUES (?1, ?2)
                     ON CONFLICT (key) DO UPDATE SET value = excluded.value",
                    params![format!("frozen:{sheet}:{axis}"), if on { "1" } else { "0" }],
                )
                .map_err(|e| e.to_string())?;
            }
        }
        tx.commit().map_err(|e| e.to_string())?;
        let (frozen_row, frozen_column) = self.frozen(sheet)?;
        Ok(json!({ "frozenRow": frozen_row, "frozenColumn": frozen_column }))
    }
}
