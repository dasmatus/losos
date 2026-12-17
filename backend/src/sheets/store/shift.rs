//! Inserting and deleting a row, with everything that hangs off it.

use super::{table, Store};
use crate::cloud::convert::Signed;
use rusqlite::{params, Transaction};
use serde_json::{json, Value};

impl Store {
    /// Inserts a blank row above `row`, or deletes `row` and closes the gap;
    /// the row number is always a bound parameter. Styles and MDX sources
    /// move with the row in the same transaction.
    /// # Errors
    /// A workbook, sheet or row that is not there, or a database error.
    pub fn shift_row(&mut self, sheet: &str, row: u64, insert: bool) -> Result<Value, String> {
        let t = table(sheet)?;
        self.sheet_exists(sheet)?;
        if row == 0 || row > 1_000_000 {
            return Err("row out of range".to_string());
        }
        let highest: Option<i64> = self
            .conn
            .query_row(&format!("SELECT MAX(\"_row\") FROM \"{t}\""), [], |r| {
                r.get(0)
            })
            .map_err(|e| e.to_string())?;
        if insert && highest.unwrap_or(0) >= 1_000_000 {
            return Err("too many rows".to_string());
        }
        let tx = self.conn.transaction().map_err(|e| e.to_string())?;
        Self::shift_table(&tx, &t, row, insert)?;
        Self::shift_attached(&tx, sheet, row, insert)?;
        Self::shift_charts(&tx, sheet, row, insert)?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(json!({ "ok": true, "row": row }))
    }

    /// The sheet's own rows, renumbered.
    fn shift_table(tx: &Transaction, table: &str, row: u64, insert: bool) -> Result<(), String> {
        if insert {
            // Move the rows through negative values first: adding one in place
            // can collide with the row above it (row 2 becomes 3 while 3 still
            // exists), which SQLite reports as a UNIQUE constraint failure on
            // the primary key.
            tx.execute(
                &format!("UPDATE \"{table}\" SET \"_row\" = -\"_row\" WHERE \"_row\" >= ?1"),
                params![row.signed()],
            )
            .map_err(|e| e.to_string())?;
            tx.execute(
                &format!("UPDATE \"{table}\" SET \"_row\" = -\"_row\" + 1 WHERE \"_row\" <= ?1"),
                params![-(row.signed())],
            )
            .map_err(|e| e.to_string())?;
        } else {
            tx.execute(
                &format!("DELETE FROM \"{table}\" WHERE \"_row\" = ?1"),
                params![row.signed()],
            )
            .map_err(|e| e.to_string())?;
            tx.execute(
                &format!("UPDATE \"{table}\" SET \"_row\" = \"_row\" - 1 WHERE \"_row\" > ?1"),
                params![row.signed()],
            )
            .map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    /// Styles, MDX sources and merges move with their row.
    fn shift_attached(tx: &Transaction, sheet: &str, row: u64, insert: bool) -> Result<(), String> {
        for (select, delete, insert_sql, table_name) in [
            (
                "SELECT row, field, style FROM cell_styles WHERE sheet = ?1 AND row >= ?2",
                "DELETE FROM cell_styles WHERE sheet = ?1 AND row >= ?2",
                "INSERT OR REPLACE INTO cell_styles (sheet, row, field, style) VALUES (?1, ?2, ?3, ?4)",
                "styles",
            ),
            (
                "SELECT row, col, source FROM mdx_docs WHERE sheet = ?1 AND row >= ?2",
                "DELETE FROM mdx_docs WHERE sheet = ?1 AND row >= ?2",
                "INSERT OR REPLACE INTO mdx_docs (sheet, row, col, source) VALUES (?1, ?2, ?3, ?4)",
                "mdx",
            ),
        ] {
            let entries: Vec<(i64, String, String)> = tx
                .prepare(select)
                .and_then(|mut statement| {
                    statement
                        .query_map(params![sheet, row.signed()], |r| {
                            Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?))
                        })?
                        .collect::<Result<Vec<_>, _>>()
                })
                .map_err(|e| e.to_string())?;
            tx.execute(delete, params![sheet, row.signed()])
                .map_err(|e| e.to_string())?;
            for (at, column, value) in entries {
                if !insert && at == row.signed() {
                    continue;
                }
                let next = if insert { at + 1 } else { at - 1 };
                if table_name == "styles" && value.len() > 4096 {
                    return Err("style is too large".to_string());
                }
                tx.execute(insert_sql, params![sheet, next, column, value])
                    .map_err(|e| e.to_string())?;
            }
        }
        if insert {
            tx.execute(
                "UPDATE cell_merges SET row = row + 1 WHERE sheet = ?1 AND row >= ?2",
                params![sheet, row.signed()],
            )
            .map_err(|e| e.to_string())?;
        } else {
            tx.execute(
                "DELETE FROM cell_merges WHERE sheet = ?1 AND row = ?2",
                params![sheet, row.signed()],
            )
            .map_err(|e| e.to_string())?;
            tx.execute(
                "UPDATE cell_merges SET row = row - 1 WHERE sheet = ?1 AND row > ?2",
                params![sheet, row.signed()],
            )
            .map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    /// A chart's window follows the rows it covers. A range emptied by a
    /// delete is dropped rather than left pointing at the wrong values.
    fn shift_charts(tx: &Transaction, sheet: &str, row: u64, insert: bool) -> Result<(), String> {
        let charts: Vec<(String, String)> = tx
            .prepare("SELECT id, definition FROM cell_charts WHERE sheet = ?1")
            .and_then(|mut statement| {
                statement
                    .query_map(params![sheet], |r| {
                        Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
                    })?
                    .collect::<Result<Vec<_>, _>>()
            })
            .map_err(|e| e.to_string())?;
        for (chart_id, stored) in charts {
            let Ok(mut definition) = serde_json::from_str::<Value>(&stored) else {
                continue;
            };
            let Some(range) = definition.get_mut("range").and_then(Value::as_object_mut) else {
                continue;
            };
            let Some(start) = range.get("startRow").and_then(Value::as_u64) else {
                continue;
            };
            let Some(end) = range.get("endRow").and_then(Value::as_u64) else {
                continue;
            };
            let next_start = if insert {
                if start >= row {
                    start + 1
                } else {
                    start
                }
            } else if start > row {
                start - 1
            } else {
                start
            };
            let next_end = if insert {
                if end >= row {
                    end + 1
                } else {
                    end
                }
            } else if end >= row {
                end - 1
            } else {
                end
            };
            if next_start == 0 || next_end < next_start {
                tx.execute("DELETE FROM cell_charts WHERE id = ?1", params![chart_id])
                    .map_err(|e| e.to_string())?;
                continue;
            }
            range.insert("startRow".to_string(), json!(next_start));
            range.insert("endRow".to_string(), json!(next_end));
            let updated = serde_json::to_string(&definition).map_err(|e| e.to_string())?;
            tx.execute(
                "UPDATE cell_charts SET definition = ?1 WHERE id = ?2",
                params![updated, chart_id],
            )
            .map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}
