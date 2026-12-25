//! Second factors in the store, beside the sessions: one sealed
//! authenticator app secret per person, any number of passkeys, and the
//! random handle each person's passkeys carry. Plain SQL over a borrowed
//! database, so `losos-login` and lososd ([`crate::login`]) share it.

use crate::signon::sql::{SqlDb, SqlValue};

/// A person's authenticator app.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct AppRow {
    sealed: Vec<u8>,
    created: u64,
    used_step: Option<u64>,
}

/// One passkey or security key.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, take(id, label), build)]
pub struct PasskeyRow {
    id: Vec<u8>,
    name: String,
    label: String,
    cose: Vec<u8>,
    sign_count: u32,
    created: u64,
    used: Option<u64>,
}

/// What a person has, without any secret.
#[derive(Debug, Clone, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, take(passkeys), new)]
pub struct Summary {
    app: bool,
    passkeys: Vec<String>,
}

/// The factor tables through one database.
#[derive(losos_fields::Fields)]
#[fields(get, edit)]
pub struct Rows<'c> {
    db: &'c SqlDb,
}

impl<'c> Rows<'c> {
    #[must_use]
    pub fn new(db: &'c SqlDb) -> Rows<'c> {
        Rows { db }
    }

    pub(super) fn stamp(seconds: u64) -> i64 {
        i64::try_from(seconds).unwrap_or(i64::MAX)
    }

    pub(super) fn seconds(stamp: i64) -> u64 {
        u64::try_from(stamp).unwrap_or(0)
    }

    /// Make the tables if they are missing.
    ///
    /// # Errors
    /// When the database fails.
    pub fn create(&self) -> anyhow::Result<()> {
        self.db.execute_batch(&[
            "CREATE TABLE IF NOT EXISTS totp (
               name TEXT PRIMARY KEY, sealed BLOB NOT NULL, created INTEGER NOT NULL,
               used_step INTEGER)",
            "CREATE TABLE IF NOT EXISTS passkeys (
               id BLOB PRIMARY KEY, name TEXT NOT NULL, label TEXT NOT NULL, cose BLOB NOT NULL,
               sign_count INTEGER NOT NULL, created INTEGER NOT NULL, used INTEGER)",
            "CREATE INDEX IF NOT EXISTS passkeys_name ON passkeys (name)",
            "CREATE TABLE IF NOT EXISTS passkey_people (
               name TEXT PRIMARY KEY, handle BLOB NOT NULL UNIQUE)",
        ])?;
        self.add_carried_columns()
    }

    /// `name`'s authenticator app, if they added one.
    ///
    /// # Errors
    /// When the database fails.
    pub fn app(&self, name: &str) -> anyhow::Result<Option<AppRow>> {
        let row = self.db.query_opt(
            "SELECT sealed, created, used_step FROM totp WHERE name = ?1",
            &[SqlValue::text(name)],
        )?;
        row.map(|row| {
            Ok(AppRow {
                sealed: row.blob(0)?,
                created: Self::seconds(row.int(1)?),
                used_step: row.opt_int(2)?.map(Self::seconds),
            })
        })
        .transpose()
    }

    /// Keep `sealed` as `name`'s app, replacing one they had, with the
    /// step its first code was taken in.
    ///
    /// # Errors
    /// When the database fails.
    pub fn put_app(&self, name: &str, sealed: &[u8], step: u64, now: u64) -> anyhow::Result<()> {
        self.db.execute(
            "INSERT OR REPLACE INTO totp (name, sealed, created, used_step)
             VALUES (?1, ?2, ?3, ?4)",
            &[
                SqlValue::text(name),
                SqlValue::blob(sealed),
                SqlValue::Int(Self::stamp(now)),
                SqlValue::Int(Self::stamp(step)),
            ],
        )?;
        Ok(())
    }

    /// Take `step` as used for `name`'s app; false when that step or a
    /// later one was taken already, so a code is good once.
    ///
    /// # Errors
    /// When the database fails.
    pub fn use_step(&self, name: &str, step: u64) -> anyhow::Result<bool> {
        let changed = self.db.execute(
            "UPDATE totp SET used_step = ?2 WHERE name = ?1 AND (used_step IS NULL OR used_step < ?2)",
            &[SqlValue::text(name), SqlValue::Int(Self::stamp(step))],
        )?;
        Ok(changed == 1)
    }

    /// Remove `name`'s app; whether there was one.
    ///
    /// # Errors
    /// When the database fails.
    pub fn remove_app(&self, name: &str) -> anyhow::Result<bool> {
        Ok(self
            .db
            .execute("DELETE FROM totp WHERE name = ?1", &[SqlValue::text(name)])?
            > 0)
    }
}
