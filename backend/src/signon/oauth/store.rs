//! The device flow's SQLite file: device codes waiting for a person, and
//! the tokens handed out. Every code and token is kept as its SHA-256, so
//! a copy of the file opens nothing. [`super::device_rows`] has the codes
//! and [`super::token_rows`] the tokens.

use rusqlite::Connection;
use std::path::Path;
use std::sync::{Mutex, MutexGuard};

/// The file.
pub struct Grants {
    pub(super) conn: Mutex<Connection>,
}

impl Grants {
    /// Open (or create) the file at `path`.
    ///
    /// # Errors
    /// When SQLite cannot open or set up the file.
    pub fn open(path: &Path) -> anyhow::Result<Grants> {
        Self::setup(Connection::open(path)?)
    }

    /// A store in memory, for tests.
    ///
    /// # Errors
    /// When SQLite cannot set up the tables.
    pub fn memory() -> anyhow::Result<Grants> {
        Self::setup(Connection::open_in_memory()?)
    }

    fn setup(conn: Connection) -> anyhow::Result<Grants> {
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             CREATE TABLE IF NOT EXISTS device_codes (
               digest TEXT PRIMARY KEY, user_code TEXT NOT NULL UNIQUE, client TEXT NOT NULL,
               scope TEXT NOT NULL, host TEXT NOT NULL, expires INTEGER NOT NULL,
               interval INTEGER NOT NULL, polled INTEGER, answer INTEGER NOT NULL, name TEXT);
             CREATE TABLE IF NOT EXISTS tokens (
               digest TEXT PRIMARY KEY, kind INTEGER NOT NULL, grant_id TEXT NOT NULL,
               client TEXT NOT NULL, name TEXT NOT NULL, scope TEXT NOT NULL,
               host TEXT NOT NULL, issued INTEGER NOT NULL, expires INTEGER NOT NULL,
               used INTEGER NOT NULL DEFAULT 0);
             CREATE INDEX IF NOT EXISTS tokens_grant ON tokens (grant_id);
             CREATE INDEX IF NOT EXISTS tokens_name ON tokens (name);",
        )?;
        Ok(Grants {
            conn: Mutex::new(conn),
        })
    }

    pub(super) fn lock(&self) -> MutexGuard<'_, Connection> {
        self.conn
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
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
