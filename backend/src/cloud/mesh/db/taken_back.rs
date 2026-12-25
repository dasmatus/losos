//! Shares their owner's box took back.

use super::Db;
use losos_db::{params, OptionalExtension};

impl Db {
    pub(crate) fn remove_incoming(&self, remote: &str, id: &str) -> losos_db::Result<bool> {
        Ok(self.c().execute(
            "DELETE FROM incoming_mesh WHERE remote = ?1 AND id = ?2",
            params![remote, id],
        )? > 0)
    }

    /// Whether the share is not here any more. A table that cannot be read
    /// is an error, not a yes: a copy may hold what nobody else has seen.
    pub(crate) fn taken_back(&self, id: &str) -> losos_db::Result<bool> {
        let found: Option<i64> = self
            .c()
            .query_row("SELECT 1 FROM incoming_mesh WHERE id = ?1", [id], |row| {
                row.get(0)
            })
            .optional()?;
        Ok(found.is_none())
    }
}
