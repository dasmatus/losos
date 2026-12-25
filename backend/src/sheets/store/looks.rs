//! The tables for styles, merged cells and charts, which workbooks of the
//! first builds do not have.

use losos_db::{Connection, Result};

pub(super) struct Looks;

impl Looks {
    /// Makes the ones that are missing. It looks first, because the engine
    /// takes the write lock even for a table that is there, and a reader
    /// would wait for whoever writes.
    pub(super) fn ready(conn: &Connection) -> Result<()> {
        let found: i64 = conn.query_row(
            "SELECT count(*) FROM sqlite_schema WHERE type = 'table'
             AND name IN ('cell_styles', 'cell_merges', 'cell_charts')",
            [],
            |row| row.get(0),
        )?;
        if found == 3 {
            return Ok(());
        }
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS cell_styles (
               sheet TEXT NOT NULL, row INTEGER NOT NULL, field TEXT NOT NULL,
               style TEXT NOT NULL, PRIMARY KEY (sheet, row, field));
             CREATE TABLE IF NOT EXISTS cell_merges (
               sheet TEXT NOT NULL, row INTEGER NOT NULL, field TEXT NOT NULL,
               rowspan INTEGER NOT NULL, colspan INTEGER NOT NULL,
               PRIMARY KEY (sheet, row, field));
             CREATE TABLE IF NOT EXISTS cell_charts (
               id TEXT PRIMARY KEY, sheet TEXT NOT NULL, definition TEXT NOT NULL);",
        )
    }
}
