//! Authelia's database, opened read-only: its schema version, the check
//! value its key must open, the authenticator apps, the passkeys and the
//! handles they name people by.

use rusqlite::{params, Connection, OpenFlags, OptionalExtension};
use std::path::Path;

/// One authenticator app, its secret still sealed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct App {
    pub name: String,
    pub algorithm: String,
    pub digits: i64,
    pub period: i64,
    pub sealed: Vec<u8>,
}

/// One passkey, its public key still sealed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Passkey {
    pub rp_id: String,
    pub name: String,
    pub label: String,
    pub kid: String,
    pub sealed: Vec<u8>,
    pub sign_count: i64,
    pub legacy: bool,
    pub created: Option<i64>,
    pub used: Option<i64>,
}

/// The database.
pub struct Source {
    conn: Connection,
}

impl Source {
    /// Open the file at `path` read-only; it is never written.
    ///
    /// # Errors
    /// When the file is missing or SQLite cannot open it.
    pub fn open(path: &Path) -> anyhow::Result<Source> {
        if !path.exists() {
            anyhow::bail!("there is no Authelia database at {}", path.display());
        }
        let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
        Ok(Source {
            conn: Connection::open_with_flags(path, flags)?,
        })
    }

    /// The schema version of the last migration Authelia ran.
    ///
    /// # Errors
    /// When SQLite fails or no migration is recorded.
    pub fn version(&self) -> rusqlite::Result<i64> {
        self.conn.query_row(
            "SELECT version_after FROM migrations ORDER BY id DESC LIMIT 1",
            [],
            |row| row.get(0),
        )
    }

    /// The sealed value Authelia checks its key with, if it keeps one.
    ///
    /// # Errors
    /// When SQLite fails.
    pub fn check(&self) -> rusqlite::Result<Option<Vec<u8>>> {
        self.conn
            .query_row(
                "SELECT value FROM encryption WHERE name = 'check'",
                [],
                |row| row.get(0),
            )
            .optional()
    }

    /// Every authenticator app.
    ///
    /// # Errors
    /// When SQLite fails.
    pub fn apps(&self) -> rusqlite::Result<Vec<App>> {
        let mut query = self.conn.prepare(
            "SELECT username, algorithm, digits, period, secret FROM totp_configurations
             ORDER BY id",
        )?;
        let rows = query.query_map([], |row| {
            Ok(App {
                name: row.get(0)?,
                algorithm: row.get(1)?,
                digits: row.get(2)?,
                period: row.get(3)?,
                sealed: row.get(4)?,
            })
        })?;
        rows.collect()
    }

    /// Every passkey, with its times as seconds since the epoch.
    ///
    /// # Errors
    /// When SQLite fails.
    pub fn passkeys(&self) -> rusqlite::Result<Vec<Passkey>> {
        let mut query = self.conn.prepare(
            "SELECT rpid, username, description, kid, public_key, sign_count, legacy,
                    CAST(strftime('%s', created_at) AS INTEGER),
                    CAST(strftime('%s', last_used_at) AS INTEGER)
             FROM webauthn_credentials ORDER BY id",
        )?;
        let rows = query.query_map([], |row| {
            Ok(Passkey {
                rp_id: row.get::<_, Option<String>>(0)?.unwrap_or_default(),
                name: row.get(1)?,
                label: row.get(2)?,
                kid: row.get(3)?,
                sealed: row.get(4)?,
                sign_count: row.get::<_, Option<i64>>(5)?.unwrap_or(0),
                legacy: row.get(6)?,
                created: row.get(7)?,
                used: row.get(8)?,
            })
        })?;
        rows.collect()
    }

    /// The handle `name`'s passkeys for `rp_id` name them by, if any.
    ///
    /// # Errors
    /// When SQLite fails.
    pub fn handle(&self, rp_id: &str, name: &str) -> rusqlite::Result<Option<Vec<u8>>> {
        self.conn
            .query_row(
                "SELECT userid FROM webauthn_users WHERE rpid = ?1 AND username = ?2",
                params![rp_id, name],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .map(|found| found.map(String::into_bytes))
    }
}
