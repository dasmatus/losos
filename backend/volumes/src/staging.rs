//! The blocks a copy that is catching up puts aside until it has them all.

use crate::block::{Block, Version};
use crate::store::{Sql, Store};

impl Store {
    /// Put blocks aside; `first` drops what an earlier try left there.
    ///
    /// # Errors
    /// SQLite's.
    pub fn stage(&mut self, first: bool, blocks: &[Block]) -> Sql<()> {
        let change = self.db.transaction()?;
        if first {
            change.execute("DELETE FROM staged", [])?;
        }
        Self::put(&change, "staged", blocks)?;
        change.commit()
    }

    /// Take the blocks put aside, drop those in `forget`, stand at `to`.
    ///
    /// # Errors
    /// SQLite's.
    pub fn adopt(&mut self, to: Version, forget: &[u64]) -> Sql<()> {
        let change = self.db.transaction()?;
        for index in forget {
            change.execute("DELETE FROM blocks WHERE place = ?1", [Self::place(*index)])?;
        }
        change.execute_batch(
            "INSERT OR REPLACE INTO blocks SELECT * FROM staged;
             DELETE FROM staged;",
        )?;
        Self::stand_at(&change, to)?;
        change.commit()
    }
}
