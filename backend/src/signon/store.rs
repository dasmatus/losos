//! Sessions in SQLite, keyed by the SHA-256 of their token.
//!
//! One row per session: who, how far they got at sign-in, whether they
//! asked to stay signed in, and when it began and was last used. A session
//! past either limit ([`super::lifetime::Lifetime`]) is deleted when read.

use super::lifetime::Lifetime;
use super::rules::Level;
use super::token::Token;
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;
use std::sync::Mutex;

/// A live session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub name: String,
    pub level: Level,
    pub remember: bool,
    pub created: u64,
}

/// The session file.
pub struct Store {
    conn: Mutex<Connection>,
}

impl Store {
    /// Open (or create) the session file at `path`.
    ///
    /// # Errors
    /// When SQLite cannot open or set up the file.
    pub fn open(path: &Path) -> anyhow::Result<Store> {
        Self::setup(Connection::open(path)?)
    }

    /// A store in memory, for tests.
    ///
    /// # Errors
    /// When SQLite cannot set up the table.
    pub fn memory() -> anyhow::Result<Store> {
        Self::setup(Connection::open_in_memory()?)
    }

    fn setup(conn: Connection) -> anyhow::Result<Store> {
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             CREATE TABLE IF NOT EXISTS sessions (
               digest TEXT PRIMARY KEY, name TEXT NOT NULL, level INTEGER NOT NULL,
               remember INTEGER NOT NULL, created INTEGER NOT NULL, seen INTEGER NOT NULL);
             CREATE INDEX IF NOT EXISTS sessions_name ON sessions (name);",
        )?;
        super::factor::rows::Rows::new(&conn).create()?;
        Ok(Store {
            conn: Mutex::new(conn),
        })
    }

    /// Seconds as SQLite keeps them.
    fn stamp(seconds: u64) -> i64 {
        i64::try_from(seconds).unwrap_or(i64::MAX)
    }

    /// Seconds read back from SQLite; a negative value reads as 0.
    fn seconds(stamp: i64) -> u64 {
        u64::try_from(stamp).unwrap_or(0)
    }

    pub(super) fn lock(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Begin a session for `name` and hand back its token.
    ///
    /// # Errors
    /// When there are no random bytes or the row cannot be written.
    pub fn begin(
        &self,
        name: &str,
        level: Level,
        remember: bool,
        now: u64,
    ) -> anyhow::Result<Token> {
        let token = Token::fresh()?;
        self.lock().execute(
            "INSERT INTO sessions (digest, name, level, remember, created, seen)
             VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
            params![
                token.digest(),
                name,
                level.number(),
                remember,
                Self::stamp(now)
            ],
        )?;
        Ok(token)
    }

    /// The session behind `token` at `now`, marked as used; nothing if it
    /// is unknown or past a limit (and then it is deleted).
    ///
    /// # Errors
    /// When SQLite fails.
    pub fn find(&self, token: &Token, now: u64) -> anyhow::Result<Option<Session>> {
        let conn = self.lock();
        let digest = token.digest();
        let row = conn
            .query_row(
                "SELECT name, level, remember, created, seen FROM sessions WHERE digest = ?1",
                params![digest],
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, i64>(1)?,
                        r.get::<_, bool>(2)?,
                        r.get::<_, i64>(3)?,
                        r.get::<_, i64>(4)?,
                    ))
                },
            )
            .optional()?;
        let Some((name, level, remember, created, seen)) = row else {
            return Ok(None);
        };
        let (created, seen) = (Self::seconds(created), Self::seconds(seen));
        let idle = now.saturating_sub(seen) >= Lifetime::idle(remember);
        let old = now.saturating_sub(created) >= Lifetime::absolute(remember);
        let level = Level::from_number(level);
        let (false, false, Some(level)) = (idle, old, level) else {
            conn.execute("DELETE FROM sessions WHERE digest = ?1", params![digest])?;
            return Ok(None);
        };
        conn.execute(
            "UPDATE sessions SET seen = ?2 WHERE digest = ?1",
            params![digest, Self::stamp(now)],
        )?;
        Ok(Some(Session {
            name,
            level,
            remember,
            created,
        }))
    }

    /// End the session behind `token`.
    ///
    /// # Errors
    /// When SQLite fails.
    pub fn end(&self, token: &Token) -> anyhow::Result<()> {
        self.lock().execute(
            "DELETE FROM sessions WHERE digest = ?1",
            params![token.digest()],
        )?;
        Ok(())
    }

    /// End every session of `name`, as when they are removed or disabled.
    ///
    /// # Errors
    /// When SQLite fails.
    pub fn end_person(&self, name: &str) -> anyhow::Result<usize> {
        Ok(self
            .lock()
            .execute("DELETE FROM sessions WHERE name = ?1", params![name])?)
    }

    /// Delete every session past its limits at `now`.
    ///
    /// # Errors
    /// When SQLite fails.
    pub fn sweep(&self, now: u64) -> anyhow::Result<usize> {
        Ok(self.lock().execute(
            "DELETE FROM sessions WHERE
               (remember = 0 AND (?1 - seen >= ?2 OR ?1 - created >= ?3))
               OR (remember = 1 AND (?1 - seen >= ?4 OR ?1 - created >= ?4))",
            params![
                Self::stamp(now),
                Self::stamp(Lifetime::idle(false)),
                Self::stamp(Lifetime::absolute(false)),
                Self::stamp(Lifetime::idle(true)),
            ],
        )?)
    }
}
