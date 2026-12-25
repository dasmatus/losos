//! The files a person starred.

use super::{get, row_entry, Entry, Result, Store, StoreError, COLUMNS};
use losos_db::params;
use std::sync::PoisonError;

impl Store {
    pub(crate) fn favorites(&self, owner: &str) -> Result<Vec<Entry>> {
        let db = self.db.lock().unwrap_or_else(PoisonError::into_inner);
        let mut stmt = db.prepare(&format!(
            "SELECT {COLUMNS} FROM files f JOIN favorites v ON v.file = f.id AND v.owner = f.owner WHERE f.owner = ?1 ORDER BY f.dir DESC, f.name COLLATE NOCASE"
        ))?;
        let rows = stmt.query_map(params![owner], row_entry)?;
        Ok(rows.collect::<losos_db::Result<_>>()?)
    }

    pub(crate) fn set_favorite(&self, owner: &str, path: &str, on: bool) -> Result<Entry> {
        let db = self.db.lock().unwrap_or_else(PoisonError::into_inner);
        let e = get(&db, owner, path)?.ok_or(StoreError::NotFound)?;
        if on {
            db.execute(
                "INSERT OR IGNORE INTO favorites (owner, file) VALUES (?1, ?2)",
                params![owner, e.id],
            )?;
        } else {
            db.execute(
                "DELETE FROM favorites WHERE owner = ?1 AND file = ?2",
                params![owner, e.id],
            )?;
        }
        get(&db, owner, path)?.ok_or(StoreError::NotFound)
    }
}
