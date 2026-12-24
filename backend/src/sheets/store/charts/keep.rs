//! Storing a chart's definition: how many a sheet may hold, and whose it is.

use super::super::{new_id, Store};
use rusqlite::{params, OptionalExtension, Transaction, TransactionBehavior};

#[cfg(test)]
mod tests;

/// How many charts there may be.
pub(super) enum ChartLimit {
    PerSheet = 30,
}

impl ChartLimit {
    /// Whether the sheet can take one chart more.
    fn check(tx: &Transaction<'_>, sheet: &str) -> Result<(), String> {
        let count: i64 = tx
            .query_row(
                "SELECT COUNT(*) FROM cell_charts WHERE sheet = ?1",
                params![sheet],
                |row| row.get(0),
            )
            .map_err(|e| e.to_string())?;
        if count >= Self::PerSheet as i64 {
            return Err("too many charts on this sheet".to_string());
        }
        Ok(())
    }
}

impl Store {
    /// Stores a definition under `id`, or a new id. An id the workbook does
    /// not have is a removed chart coming back (the page's undo), so it
    /// counts as a new one; another sheet's chart is refused.
    pub(super) fn keep_chart(
        &mut self,
        sheet: &str,
        id: Option<String>,
        definition: &str,
    ) -> Result<String, String> {
        let id = id.unwrap_or_else(new_id);
        // The write lock is taken before the count, so two requests at once
        // cannot both be the thirtieth.
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| e.to_string())?;
        let owner: Option<String> = tx
            .query_row(
                "SELECT sheet FROM cell_charts WHERE id = ?1",
                params![id],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        match owner {
            Some(owner) if owner == sheet => tx.execute(
                "UPDATE cell_charts SET definition = ?1 WHERE id = ?2",
                params![definition, id],
            ),
            Some(_) => return Err("no such chart on this sheet".to_string()),
            None => {
                ChartLimit::check(&tx, sheet)?;
                tx.execute(
                    "INSERT INTO cell_charts (id, sheet, definition) VALUES (?1, ?2, ?3)",
                    params![id, sheet, definition],
                )
            }
        }
        .map_err(|e| e.to_string())?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(id)
    }
}
