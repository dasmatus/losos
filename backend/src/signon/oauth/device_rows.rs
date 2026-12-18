//! The device codes table of [`Grants`]: one row per code, from the
//! client's request until it is answered, polled to the end or expired.

use super::store::Grants;
use rusqlite::{params, OptionalExtension};

/// What the person said about a device code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Waiting,
    Approved,
    Denied,
}

impl Answer {
    fn number(self) -> i64 {
        match self {
            Self::Waiting => 0,
            Self::Approved => 1,
            Self::Denied => 2,
        }
    }

    fn from_number(number: i64) -> Answer {
        match number {
            1 => Self::Approved,
            2 => Self::Denied,
            _ => Self::Waiting,
        }
    }
}

/// A device code as stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pending {
    pub digest: String,
    pub user_code: String,
    pub client: String,
    pub scope: String,
    pub host: String,
    pub expires: u64,
    pub interval: u64,
    pub polled: Option<u64>,
    pub answer: Answer,
    pub name: Option<String>,
}

impl Grants {
    /// Keep a new device code.
    ///
    /// # Errors
    /// When SQLite fails, a clash of user codes included.
    pub fn put_device(&self, pending: &Pending) -> anyhow::Result<()> {
        self.lock().execute(
            "INSERT INTO device_codes
               (digest, user_code, client, scope, host, expires, interval, polled, answer, name)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, NULL, ?8, NULL)",
            params![
                pending.digest,
                pending.user_code,
                pending.client,
                pending.scope,
                pending.host,
                Self::stamp(pending.expires),
                Self::stamp(pending.interval),
                pending.answer.number(),
            ],
        )?;
        Ok(())
    }

    /// The device code whose digest or user code (`column`) is `value`.
    fn device_where(&self, column: &str, value: &str) -> anyhow::Result<Option<Pending>> {
        let sql = format!(
            "SELECT digest, user_code, client, scope, host, expires, interval, polled, answer, name
             FROM device_codes WHERE {column} = ?1"
        );
        Ok(self
            .lock()
            .query_row(&sql, params![value], |row| {
                Ok(Pending {
                    digest: row.get(0)?,
                    user_code: row.get(1)?,
                    client: row.get(2)?,
                    scope: row.get(3)?,
                    host: row.get(4)?,
                    expires: Self::seconds(row.get(5)?),
                    interval: Self::seconds(row.get(6)?),
                    polled: row.get::<_, Option<i64>>(7)?.map(Self::seconds),
                    answer: Answer::from_number(row.get(8)?),
                    name: row.get(9)?,
                })
            })
            .optional()?)
    }

    /// The device code with this digest.
    ///
    /// # Errors
    /// When SQLite fails.
    pub fn device(&self, digest: &str) -> anyhow::Result<Option<Pending>> {
        self.device_where("digest", digest)
    }

    /// The device code a person typed.
    ///
    /// # Errors
    /// When SQLite fails.
    pub fn device_by_user_code(&self, code: &str) -> anyhow::Result<Option<Pending>> {
        self.device_where("user_code", code)
    }

    /// Note a poll at `now` and the interval asked of the next one.
    ///
    /// # Errors
    /// When SQLite fails.
    pub fn polled(&self, digest: &str, now: u64, interval: u64) -> anyhow::Result<()> {
        self.lock().execute(
            "UPDATE device_codes SET polled = ?2, interval = ?3 WHERE digest = ?1",
            params![digest, Self::stamp(now), Self::stamp(interval)],
        )?;
        Ok(())
    }

    /// Record `answer` by `name` on a code still waiting at `now`; false
    /// when there is no such code.
    ///
    /// # Errors
    /// When SQLite fails.
    pub fn answer(&self, code: &str, answer: Answer, name: &str, now: u64) -> anyhow::Result<bool> {
        let changed = self.lock().execute(
            "UPDATE device_codes SET answer = ?2, name = ?3
             WHERE user_code = ?1 AND answer = 0 AND expires > ?4",
            params![code, answer.number(), name, Self::stamp(now)],
        )?;
        Ok(changed == 1)
    }

    /// Forget a device code.
    ///
    /// # Errors
    /// When SQLite fails.
    pub fn drop_device(&self, digest: &str) -> anyhow::Result<()> {
        self.lock().execute(
            "DELETE FROM device_codes WHERE digest = ?1",
            params![digest],
        )?;
        Ok(())
    }
}
