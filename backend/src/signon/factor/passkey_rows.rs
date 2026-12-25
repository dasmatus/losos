//! Passkey rows: the keys themselves and each person's handle, the
//! random bytes a passkey names its person by instead of their name.

use super::rows::{PasskeyRow, Rows};
use crate::signon::sql::{SqlRow, SqlValue};

impl Rows<'_> {
    fn passkey_of(row: &SqlRow) -> anyhow::Result<PasskeyRow> {
        Ok(PasskeyRow::build()
            .id(row.blob(0)?)
            .name(row.text(1)?)
            .label(row.text(2)?)
            .cose(row.blob(3)?)
            .sign_count(u32::try_from(row.int(4)?).unwrap_or(u32::MAX))
            .created(Self::seconds(row.int(5)?))
            .used(row.opt_int(6)?.map(Self::seconds))
            .done())
    }

    /// `name`'s passkeys, oldest first.
    ///
    /// # Errors
    /// When the database fails.
    pub fn passkeys(&self, name: &str) -> anyhow::Result<Vec<PasskeyRow>> {
        let rows = self.db().query(
            "SELECT id, name, label, cose, sign_count, created, used FROM passkeys
             WHERE name = ?1 ORDER BY created, rowid",
            &[SqlValue::text(name)],
        )?;
        rows.iter().map(Self::passkey_of).collect()
    }

    /// The passkey with credential id `id`, whoever's it is.
    ///
    /// # Errors
    /// When the database fails.
    pub fn passkey(&self, id: &[u8]) -> anyhow::Result<Option<PasskeyRow>> {
        let row = self.db().query_opt(
            "SELECT id, name, label, cose, sign_count, created, used
             FROM passkeys WHERE id = ?1",
            &[SqlValue::blob(id)],
        )?;
        row.as_ref().map(Self::passkey_of).transpose()
    }

    /// Keep a new passkey.
    ///
    /// # Errors
    /// When the database fails, as for an id that is already kept.
    pub fn add_passkey(&self, key: &PasskeyRow) -> anyhow::Result<()> {
        self.db().execute(
            "INSERT INTO passkeys (id, name, label, cose, sign_count, created, used)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, NULL)",
            &[
                SqlValue::blob(key.id()),
                SqlValue::text(key.name()),
                SqlValue::text(key.label()),
                SqlValue::blob(key.cose()),
                SqlValue::Int(i64::from(key.sign_count())),
                SqlValue::Int(Self::stamp(key.created())),
            ],
        )?;
        Ok(())
    }

    /// Count a use of passkey `id`: its new signature counter, at `now`.
    ///
    /// # Errors
    /// When the database fails.
    pub fn touch_passkey(&self, id: &[u8], sign_count: u32, now: u64) -> anyhow::Result<()> {
        self.db().execute(
            "UPDATE passkeys SET sign_count = ?2, used = ?3 WHERE id = ?1",
            &[
                SqlValue::blob(id),
                SqlValue::Int(i64::from(sign_count)),
                SqlValue::Int(Self::stamp(now)),
            ],
        )?;
        Ok(())
    }

    /// Remove `name`'s passkey `id`; whether it was theirs.
    ///
    /// # Errors
    /// When the database fails.
    pub fn remove_passkey(&self, name: &str, id: &[u8]) -> anyhow::Result<bool> {
        Ok(self.db().execute(
            "DELETE FROM passkeys WHERE name = ?1 AND id = ?2",
            &[SqlValue::text(name), SqlValue::blob(id)],
        )? > 0)
    }

    /// The handle `name`'s passkeys carry, if they have one.
    ///
    /// # Errors
    /// When the database fails.
    pub fn handle(&self, name: &str) -> anyhow::Result<Option<Vec<u8>>> {
        let row = self.db().query_opt(
            "SELECT handle FROM passkey_people WHERE name = ?1",
            &[SqlValue::text(name)],
        )?;
        row.map(|row| row.blob(0)).transpose()
    }

    /// `name`'s handle, keeping `fresh` as it when they have none yet.
    ///
    /// # Errors
    /// When the database fails.
    pub fn handle_or(&self, name: &str, fresh: &[u8]) -> anyhow::Result<Vec<u8>> {
        self.db().execute(
            "INSERT OR IGNORE INTO passkey_people (name, handle) VALUES (?1, ?2)",
            &[SqlValue::text(name), SqlValue::blob(fresh)],
        )?;
        Ok(self.handle(name)?.unwrap_or_else(|| fresh.to_vec()))
    }
}
