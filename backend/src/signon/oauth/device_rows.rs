//! The device codes table of [`Grants`]: one row per code, from the
//! client's request until it is answered, polled to the end or expired.

use super::store::Grants;
use crate::signon::rules::Level;
use crate::signon::sql::SqlValue;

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
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(
    get(
        digest, user_code, client, scope, host, expires, interval, polled, answer, name
    ),
    copy(level),
    take(scope),
    build
)]
pub struct Pending {
    digest: String,
    user_code: String,
    client: String,
    scope: String,
    host: String,
    expires: u64,
    interval: u64,
    polled: Option<u64>,
    answer: Answer,
    name: Option<String>,
    /// How far the session that answered it had got.
    level: Level,
}

impl Grants {
    /// Keep a new device code.
    ///
    /// # Errors
    /// When the store fails, a clash of user codes included.
    pub fn put_device(&self, pending: &Pending) -> anyhow::Result<()> {
        self.db().execute(
            "INSERT INTO device_codes
               (digest, user_code, client, scope, host, expires, interval, polled, answer, name)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, NULL, ?8, NULL)",
            &[
                SqlValue::text(&pending.digest),
                SqlValue::text(&pending.user_code),
                SqlValue::text(&pending.client),
                SqlValue::text(&pending.scope),
                SqlValue::text(&pending.host),
                SqlValue::Int(Self::stamp(pending.expires)),
                SqlValue::Int(Self::stamp(pending.interval)),
                SqlValue::Int(pending.answer.number()),
            ],
        )?;
        Ok(())
    }

    /// The device code whose digest or user code (`column`) is `value`.
    fn device_where(&self, column: &str, value: &str) -> anyhow::Result<Option<Pending>> {
        let sql = format!(
            "SELECT digest, user_code, client, scope, host, expires, interval, polled, answer, name, level
             FROM device_codes WHERE {column} = ?1"
        );
        let row = self.db().query_opt(&sql, &[SqlValue::text(value)])?;
        row.map(|row| {
            Ok(Pending {
                digest: row.text(0)?,
                user_code: row.text(1)?,
                client: row.text(2)?,
                scope: row.text(3)?,
                host: row.text(4)?,
                expires: Self::seconds(row.int(5)?),
                interval: Self::seconds(row.int(6)?),
                polled: row.opt_int(7)?.map(Self::seconds),
                answer: Answer::from_number(row.int(8)?),
                name: row.opt_text(9)?,
                level: Level::from_number(row.int(10)?).unwrap_or(Level::OneFactor),
            })
        })
        .transpose()
    }

    /// The device code with this digest.
    ///
    /// # Errors
    /// When the store fails.
    pub fn device(&self, digest: &str) -> anyhow::Result<Option<Pending>> {
        self.device_where("digest", digest)
    }

    /// The device code a person typed.
    ///
    /// # Errors
    /// When the store fails.
    pub fn device_by_user_code(&self, code: &str) -> anyhow::Result<Option<Pending>> {
        self.device_where("user_code", code)
    }

    /// Note a poll at `now` and the interval asked of the next one.
    ///
    /// # Errors
    /// When the store fails.
    pub fn polled(&self, digest: &str, now: u64, interval: u64) -> anyhow::Result<()> {
        self.db().execute(
            "UPDATE device_codes SET polled = ?2, interval = ?3 WHERE digest = ?1",
            &[
                SqlValue::text(digest),
                SqlValue::Int(Self::stamp(now)),
                SqlValue::Int(Self::stamp(interval)),
            ],
        )?;
        Ok(())
    }

    /// Record `answer` by `name`, from a session at `level`, on a code still
    /// waiting at `now`; false when there is no such code.
    ///
    /// # Errors
    /// When the store fails.
    pub fn answer(
        &self,
        code: &str,
        answer: Answer,
        (name, level): (&str, Level),
        now: u64,
    ) -> anyhow::Result<bool> {
        let changed = self.db().execute(
            "UPDATE device_codes SET answer = ?2, name = ?3, level = ?5
             WHERE user_code = ?1 AND answer = 0 AND expires > ?4",
            &[
                SqlValue::text(code),
                SqlValue::Int(answer.number()),
                SqlValue::text(name),
                SqlValue::Int(Self::stamp(now)),
                SqlValue::Int(i64::from(level.number())),
            ],
        )?;
        Ok(changed == 1)
    }

    /// Forget a device code.
    ///
    /// # Errors
    /// When the store fails.
    pub fn drop_device(&self, digest: &str) -> anyhow::Result<()> {
        self.db().execute(
            "DELETE FROM device_codes WHERE digest = ?1",
            &[SqlValue::text(digest)],
        )?;
        Ok(())
    }
}
