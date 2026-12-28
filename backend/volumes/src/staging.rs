//! The blocks a copy that is catching up puts aside until it has them all.
//! A transaction's changes must fit in memory, so they are taken in steps,
//! after a note that all are there. A copy cut short goes on before it
//! answers, and until then has no version, so an older build refuses it.

use crate::block::{Block, Version};
use crate::store::{Sql, Store};
use losos_db::{params, OptionalExtension as _};

/// How many blocks one step takes.
#[derive(Clone, Copy)]
#[repr(u32)]
enum Step {
    Blocks = 1024,
}

impl Store {
    /// The tables for it. An older build has its own, `staged`, and leaves
    /// these alone. A block to forget has no stamp here.
    pub(crate) fn make_aside(&self) -> Sql<()> {
        self.db().execute_batch(
            "CREATE TABLE IF NOT EXISTS aside
                 (place INTEGER PRIMARY KEY, stamp INTEGER, data BLOB);
             CREATE TABLE IF NOT EXISTS taking (version INTEGER);",
        )
    }

    /// Put blocks aside; `first` drops what an earlier try left there.
    ///
    /// # Errors
    /// The engine's.
    pub fn stage(&mut self, first: bool, blocks: &[Block]) -> Sql<()> {
        let change = self.db_mut().transaction()?;
        if first {
            change.execute("DELETE FROM taking", [])?;
            change.execute("DELETE FROM aside", [])?;
        }
        Self::put(&change, "aside", blocks)?;
        change.commit()
    }

    /// Take the blocks put aside, drop those in `forget`, stand at `to`.
    ///
    /// # Errors
    /// The engine's. [`Store::be_whole`] goes on from there.
    pub fn adopt(&mut self, to: Version, forget: &[u64]) -> Sql<()> {
        // Also when the commit answers with an error, it may have been kept.
        self.set_whole(false);
        let change = self.db_mut().transaction()?;
        {
            // One put aside too was written again since: it is not forgotten.
            let sql = "INSERT OR IGNORE INTO aside VALUES (?1, NULL, NULL)";
            let mut drop = change.prepare_cached(sql)?;
            for index in forget {
                drop.execute([Self::place(*index)])?;
            }
        }
        change.execute("INSERT INTO taking VALUES (?1)", [to.number()])?;
        change.execute("UPDATE meta SET version = NULL", [])?;
        change.commit()?;
        self.be_whole()
    }

    /// Finish taking what was put aside, if that was begun.
    ///
    /// # Errors
    /// The engine's.
    pub fn be_whole(&mut self) -> Sql<()> {
        if !self.is_whole() {
            self.take_aside()?;
            self.set_whole(true);
        }
        Ok(())
    }

    fn take_aside(&mut self) -> Sql<()> {
        let sql = "SELECT version FROM taking";
        let to = self.db().query_row(sql, [], |row| row.get(0)).optional()?;
        let Some(to) = to else {
            return Ok(());
        };
        while self.take_some()? {}
        let change = self.db_mut().transaction()?;
        Self::stand_at(&change, Version::new(to))?;
        change.execute("DELETE FROM taking", [])?;
        change.commit()
    }

    /// Take the next blocks; whether there were any.
    fn take_some(&mut self) -> Sql<bool> {
        let change = self.db_mut().transaction()?;
        let last: Option<i64> = change.query_row(
            "SELECT max(place) FROM (SELECT place FROM aside ORDER BY place LIMIT ?1)",
            [Step::Blocks as u32],
            |row| row.get(0),
        )?;
        let Some(last) = last else {
            return Ok(false);
        };
        for sql in [
            "DELETE FROM blocks WHERE place IN
                 (SELECT place FROM aside WHERE place <= ?1 AND stamp IS NULL)",
            "INSERT OR REPLACE INTO blocks
                 SELECT * FROM aside WHERE place <= ?1 AND stamp IS NOT NULL",
            "DELETE FROM aside WHERE place <= ?1",
        ] {
            change.execute(sql, params![last])?;
        }
        change.commit()?;
        Ok(true)
    }
}
