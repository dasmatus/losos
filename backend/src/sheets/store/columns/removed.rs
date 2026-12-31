//! Taking a column away: by hand with everything in it, or by itself once
//! nothing is left in a column that a write had made.

use super::super::{id_ok, table, Store};
use super::Columns;
use crate::cloud::convert::Signed;
use losos_db::params;
use serde_json::{json, Value};

impl Columns<'_> {
    /// Drops the empty ones of `ids` that a write had made, and the empty
    /// ones of `rows`, so a value taken back leaves nothing in an export.
    pub(in super::super) fn sweep(&mut self, ids: &[String], rows: &[u64]) -> Result<(), String> {
        for row in rows {
            self.sweep_row(*row)?;
        }
        for id in ids {
            let Ok(field) = self.find(id) else { continue };
            let (id, column) = (field.id.clone(), field.column.clone());
            if field.is_plain() && self.is_empty(&id, &column)? {
                self.drop_column(&id, &column)?;
            }
        }
        Ok(())
    }

    fn sweep_row(&self, row: u64) -> Result<(), String> {
        let mut sql = format!("DELETE FROM \"{}\" WHERE \"_row\" = ?1", table(self.sheet)?);
        for field in &self.fields {
            sql.extend([" AND \"", &field.column, "\" IS NULL"]);
        }
        for laid in ["cell_styles", "cell_merges"] {
            sql.extend([
                " AND NOT EXISTS (SELECT 1 FROM ",
                laid,
                " WHERE sheet = ?2 AND row = ?1)",
            ]);
        }
        self.tx
            .execute(&sql, params![row.signed(), self.sheet])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    /// No value, style or merge in it, and no chart that reads it.
    fn is_empty(&self, id: &str, column: &str) -> Result<bool, String> {
        let used: i64 = self
            .tx
            .query_row(
                &format!(
                    "SELECT (SELECT count(*) FROM \"{}\" WHERE \"{column}\" IS NOT NULL)
                     + (SELECT count(*) FROM cell_styles WHERE sheet = ?1 AND field = ?2)
                     + (SELECT count(*) FROM cell_merges WHERE sheet = ?1 AND field = ?2)
                     + (SELECT count(*) FROM cell_charts WHERE sheet = ?1
                        AND definition LIKE '%' || ?2 || '%')",
                    table(self.sheet)?
                ),
                params![self.sheet, id],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())?;
        Ok(used == 0)
    }

    fn drop_column(&mut self, id: &str, column: &str) -> Result<(), String> {
        let sql = format!(
            "ALTER TABLE \"{}\" DROP COLUMN \"{column}\"",
            table(self.sheet)?
        );
        self.tx.execute(&sql, []).map_err(|e| e.to_string())?;
        for sql in [
            "DELETE FROM fields WHERE sheet = ?1 AND id = ?2",
            "DELETE FROM cell_styles WHERE sheet = ?1 AND field = ?2",
        ] {
            self.tx
                .execute(sql, params![self.sheet, id])
                .map_err(|e| e.to_string())?;
        }
        self.tx
            .execute(
                "DELETE FROM mdx_docs WHERE sheet = ?1 AND col = ?2",
                params![self.sheet, column],
            )
            .map_err(|e| e.to_string())?;
        self.fields.retain(|field| field.id != id);
        Ok(())
    }

    /// A chart pointing at a removed column would draw a gap, so it goes
    /// with the column rather than silently losing its series.
    fn drop_charts_of(&self, id: &str) -> Result<(), String> {
        self.tx
            .execute(
                "DELETE FROM cell_charts WHERE sheet = ?1 AND definition LIKE '%' || ?2 || '%'",
                params![self.sheet, id],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}

impl Store {
    /// Removes a column with everything in it. Its place stays empty, so the
    /// columns after it keep their letters and formulas keep their cells.
    /// # Errors
    /// A workbook, sheet or row that is not there, or a database error.
    pub fn remove_field(&mut self, sheet: &str, field: &str) -> Result<Value, String> {
        let _ = table(sheet)?;
        self.sheet_exists(sheet)?;
        id_ok(field)?;
        let tx = self.change()?;
        let mut columns = Columns::read(&tx, sheet)?;
        let column = columns.find(field)?.column.clone();
        if columns.fields.len() <= 1 {
            return Err("at least one column is required".to_string());
        }
        columns.drop_column(field, &column)?;
        columns.drop_charts_of(field)?;
        tx.execute("DELETE FROM cell_merges WHERE sheet = ?1", params![sheet])
            .map_err(|e| e.to_string())?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(json!({ "ok": true }))
    }
}
