//! What a copy tells of itself without being whole or written to, and
//! closing it for good.

use std::path::Path;

use losos_db::Open;

use crate::block::{Block, Version};
use crate::record::Record;
use crate::store::{Sql, Store};

impl Store {
    /// The volume, and the box the copy was last promised to.
    pub(crate) fn owner(&self) -> anyhow::Result<(Record, String)> {
        let sql = "SELECT record, writer FROM meta";
        let read = |row: &losos_db::Row<'_>| Ok((row.get(0)?, row.get(1)?));
        let (record, writer): (String, String) = self.db().query_row(sql, [], read)?;
        Ok((serde_json::from_str(&record)?, writer))
    }

    /// Close the copy with everything in its one file, so that the file can
    /// take another name. The engine leaves the log as it is on closing.
    ///
    /// # Errors
    /// The engine's, or something is left in the log.
    pub fn settle(self) -> anyhow::Result<()> {
        let left: i64 = self
            .db()
            .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| row.get(0))?;
        anyhow::ensure!(left == 0, "the log is still in use");
        Ok(())
    }

    /// Open the copy at `path` and change nothing.
    ///
    /// # Errors
    /// The engine's.
    pub(crate) fn look(path: &Path) -> Sql<Self> {
        let db = Open::new().read_only().at(path)?;
        db.pragma_update("cache_size", -2048)?;
        Ok(Self::over(db, true))
    }

    /// Which of these places were never written.
    ///
    /// # Errors
    /// The engine's.
    pub fn lacks(&self, places: &[u64]) -> Sql<Vec<Block>> {
        let sql = "SELECT 1 FROM blocks WHERE place = ?1";
        let mut find = self.db().prepare_cached(sql)?;
        let mut lacking = Vec::new();
        for index in places {
            if !find.exists([Self::place(*index)])? {
                lacking.push(Block::new(*index, Version::default(), Vec::new()));
            }
        }
        Ok(lacking)
    }

    /// The next blocks past the place `after`, by place.
    pub(crate) fn next(&self, after: Option<u64>) -> Sql<Vec<Block>> {
        let mut list = self.db().prepare_cached(
            "SELECT place, stamp, data FROM blocks WHERE place > ?1 ORDER BY place LIMIT 1024",
        )?;
        let rows = list.query_map([after.map_or(-1, Self::place)], |row| {
            Ok(Block::build()
                .index(u64::try_from(row.get::<_, i64>(0)?).unwrap_or_default())
                .stamp(Version::new(row.get(1)?))
                .data(row.get(2)?)
                .done())
        })?;
        rows.collect()
    }
}
