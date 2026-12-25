//! The device flow's store: device codes waiting for a person, and the
//! tokens handed out, in SQLite or rqlite. Every code and token is kept as
//! its SHA-256, so a copy opens nothing. [`super::device_rows`] has the
//! codes and [`super::token_rows`] the tokens.

use crate::signon::sql::{RqliteAt, SqlDb, SqlValue};
use std::path::Path;

/// The grants store.
pub struct Grants {
    pub(super) db: SqlDb,
}

impl Grants {
    /// Open (or create) the file at `path`.
    ///
    /// # Errors
    /// When SQLite cannot open or set up the file.
    pub fn open(path: &Path) -> anyhow::Result<Grants> {
        Self::setup(SqlDb::open_sqlite(path)?)
    }

    /// A store in memory, for tests.
    ///
    /// # Errors
    /// When SQLite cannot set up the tables.
    pub fn memory() -> anyhow::Result<Grants> {
        Self::setup(SqlDb::memory_sqlite()?)
    }

    /// A store backed by the rqlite node at `access`.
    ///
    /// # Errors
    /// When the URL is not an `https://` one or setup fails.
    pub fn rqlite(access: &RqliteAt) -> anyhow::Result<Grants> {
        Self::setup(SqlDb::open_rqlite(access)?)
    }

    fn setup(db: SqlDb) -> anyhow::Result<Grants> {
        if !db.is_rqlite() {
            db.execute_batch(&["PRAGMA journal_mode = WAL;"])?;
        }
        db.execute_batch(&[
            "CREATE TABLE IF NOT EXISTS device_codes (
               digest TEXT PRIMARY KEY, user_code TEXT NOT NULL UNIQUE, client TEXT NOT NULL,
               scope TEXT NOT NULL, host TEXT NOT NULL, expires INTEGER NOT NULL,
               interval INTEGER NOT NULL, polled INTEGER, answer INTEGER NOT NULL, name TEXT)",
            "CREATE TABLE IF NOT EXISTS tokens (
               digest TEXT PRIMARY KEY, kind INTEGER NOT NULL, grant_id TEXT NOT NULL,
               client TEXT NOT NULL, name TEXT NOT NULL, scope TEXT NOT NULL,
               host TEXT NOT NULL, issued INTEGER NOT NULL, expires INTEGER NOT NULL,
               used INTEGER NOT NULL DEFAULT 0)",
            "CREATE INDEX IF NOT EXISTS tokens_grant ON tokens (grant_id)",
            "CREATE INDEX IF NOT EXISTS tokens_name ON tokens (name)",
        ])?;
        let grants = Grants { db };
        for table in ["device_codes", "tokens"] {
            grants.add_level(table)?;
        }
        Ok(grants)
    }

    /// Add the `level` column to a `table` made before it. What was allowed
    /// until then counts as one factor.
    fn add_level(&self, table: &str) -> anyhow::Result<()> {
        let row = self.db.query_opt(
            "SELECT COUNT(*) FROM pragma_table_info(?1) WHERE name = 'level'",
            &[SqlValue::text(table)],
        )?;
        if row.map_or(Ok(0), |row| row.int(0))? == 0 {
            let sql = format!("ALTER TABLE {table} ADD COLUMN level INTEGER NOT NULL DEFAULT 1");
            self.db.execute_batch(&[&sql])?;
        }
        Ok(())
    }

    /// Seconds as SQLite keeps them.
    pub(super) fn stamp(seconds: u64) -> i64 {
        i64::try_from(seconds).unwrap_or(i64::MAX)
    }

    /// Seconds read back; a negative value reads as 0.
    pub(super) fn seconds(stamp: i64) -> u64 {
        u64::try_from(stamp).unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_token_from_before_levels_counts_as_one_factor() {
        let grants = Grants::memory().expect("store");
        grants
            .db
            .execute_batch(&[
                "ALTER TABLE tokens DROP COLUMN level",
                "INSERT INTO tokens VALUES ('d', 1, 'g', 'losos-tui', 'eva', '', 'box', 1, 2, 0)",
            ])
            .expect("an older store");
        for _ in 0..2 {
            grants.add_level("tokens").expect("added");
        }
        let level = grants
            .db
            .query_opt("SELECT level FROM tokens WHERE name = 'eva'", &[])
            .expect("read")
            .expect("kept")
            .int(0)
            .expect("a level");
        assert_eq!(level, 1);
    }
}
