//! Sessions in SQLite or rqlite, keyed by the SHA-256 of their token.
//!
//! One row per session: who, how far they got at sign-in, whether they
//! asked to stay signed in, and when it began and was last used. A session
//! past either limit ([`super::lifetime::Lifetime`]) is deleted when read.

use super::lifetime::Lifetime;
use super::rules::Level;
use super::sql::{RqliteAt, SqlDb, SqlValue};
use super::token::Token;
use std::path::Path;

/// A live session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub name: String,
    pub level: Level,
    pub remember: bool,
    pub created: u64,
}

/// The session store.
pub struct Store {
    db: SqlDb,
}

impl Store {
    /// Open (or create) the session file at `path`.
    ///
    /// # Errors
    /// When SQLite cannot open or set up the file.
    pub fn open(path: &Path) -> anyhow::Result<Store> {
        Self::setup(SqlDb::open_sqlite(path)?)
    }

    /// A store in memory, for tests.
    ///
    /// # Errors
    /// When SQLite cannot set up the table.
    pub fn memory() -> anyhow::Result<Store> {
        Self::setup(SqlDb::memory_sqlite()?)
    }

    /// A store backed by the rqlite node at `access`.
    ///
    /// # Errors
    /// When the URL is not an `https://` one or setup fails.
    pub fn rqlite(access: &RqliteAt) -> anyhow::Result<Store> {
        Self::setup(SqlDb::open_rqlite(access)?)
    }

    fn setup(db: SqlDb) -> anyhow::Result<Store> {
        if !db.is_rqlite() {
            db.execute_batch(&["PRAGMA journal_mode = WAL;"])?;
        }
        db.execute_batch(&[
            "CREATE TABLE IF NOT EXISTS sessions (
               digest TEXT PRIMARY KEY, name TEXT NOT NULL, level INTEGER NOT NULL,
               remember INTEGER NOT NULL, created INTEGER NOT NULL, seen INTEGER NOT NULL)",
            "CREATE INDEX IF NOT EXISTS sessions_name ON sessions (name)",
        ])?;
        super::factor::rows::Rows::new(&db).create()?;
        let store = Store { db };
        store.create_known_browsers()?;
        Ok(store)
    }

    pub(crate) fn db(&self) -> &SqlDb {
        &self.db
    }

    #[must_use]
    pub(crate) fn is_rqlite(&self) -> bool {
        self.db.is_rqlite()
    }

    /// Seconds as SQLite keeps them.
    fn stamp(seconds: u64) -> i64 {
        i64::try_from(seconds).unwrap_or(i64::MAX)
    }

    /// Seconds read back from SQLite; a negative value reads as 0.
    fn seconds(stamp: i64) -> u64 {
        u64::try_from(stamp).unwrap_or(0)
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
        let token = Token::fresh(&crate::ring_crypto::RingCrypto)?;
        self.db.execute(
            "INSERT INTO sessions (digest, name, level, remember, created, seen)
             VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
            &[
                SqlValue::text(token.digest()),
                SqlValue::text(name),
                SqlValue::Int(i64::from(level.number())),
                SqlValue::from(remember),
                SqlValue::Int(Self::stamp(now)),
            ],
        )?;
        Ok(token)
    }

    /// The session behind `token` at `now`, marked as used; nothing if it
    /// is unknown or past a limit (and then it is deleted).
    ///
    /// # Errors
    /// When the store fails.
    pub fn find(&self, token: &Token, now: u64) -> anyhow::Result<Option<Session>> {
        let digest = token.digest();
        let row = self.db.query_opt(
            "SELECT name, level, remember, created, seen FROM sessions WHERE digest = ?1",
            &[SqlValue::text(&digest)],
        )?;
        let Some(row) = row else {
            return Ok(None);
        };
        let name = row.text(0)?;
        let remember = row.bool(2)?;
        let created = Self::seconds(row.int(3)?);
        let seen = Self::seconds(row.int(4)?);
        let idle = now.saturating_sub(seen) >= Lifetime::idle(remember);
        let old = now.saturating_sub(created) >= Lifetime::absolute(remember);
        let level = Level::from_number(row.int(1)?);
        let Some(level) = level else {
            self.db.execute(
                "DELETE FROM sessions WHERE digest = ?1",
                &[SqlValue::text(&digest)],
            )?;
            return Ok(None);
        };
        if idle || old {
            self.db.execute(
                "DELETE FROM sessions WHERE digest = ?1",
                &[SqlValue::text(&digest)],
            )?;
            return Ok(None);
        }
        self.db.execute(
            "UPDATE sessions SET seen = ?2 WHERE digest = ?1",
            &[SqlValue::text(&digest), SqlValue::Int(Self::stamp(now))],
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
    /// When the store fails.
    pub fn end(&self, token: &Token) -> anyhow::Result<()> {
        self.db.execute(
            "DELETE FROM sessions WHERE digest = ?1",
            &[SqlValue::text(token.digest())],
        )?;
        Ok(())
    }

    /// End every session of `name`, as when they are removed or disabled.
    ///
    /// # Errors
    /// When the store fails.
    pub fn end_person(&self, name: &str) -> anyhow::Result<usize> {
        self.db.execute(
            "DELETE FROM sessions WHERE name = ?1",
            &[SqlValue::text(name)],
        )
    }

    /// Delete every session past its limits at `now`.
    ///
    /// # Errors
    /// When the store fails.
    pub fn sweep(&self, now: u64) -> anyhow::Result<usize> {
        self.db.execute(
            "DELETE FROM sessions WHERE
               (remember = 0 AND (?1 - seen >= ?2 OR ?1 - created >= ?3))
               OR (remember = 1 AND (?1 - seen >= ?4 OR ?1 - created >= ?4))",
            &[
                SqlValue::Int(Self::stamp(now)),
                SqlValue::Int(Self::stamp(Lifetime::idle(false))),
                SqlValue::Int(Self::stamp(Lifetime::absolute(false))),
                SqlValue::Int(Self::stamp(Lifetime::idle(true))),
            ],
        )
    }
}
