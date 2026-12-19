//! Passkey rows: the keys themselves and each person's handle, the
//! random bytes a passkey names its person by instead of their name.

use super::rows::{PasskeyRow, Rows};
use rusqlite::{params, OptionalExtension};

impl Rows<'_> {
    fn passkey_of(row: &rusqlite::Row<'_>) -> rusqlite::Result<PasskeyRow> {
        Ok(PasskeyRow {
            id: row.get(0)?,
            name: row.get(1)?,
            label: row.get(2)?,
            cose: row.get(3)?,
            sign_count: u32::try_from(row.get::<_, i64>(4)?).unwrap_or(u32::MAX),
            created: Self::seconds(row.get(5)?),
            used: row.get::<_, Option<i64>>(6)?.map(Self::seconds),
        })
    }

    /// `name`'s passkeys, oldest first.
    ///
    /// # Errors
    /// When SQLite fails.
    pub fn passkeys(&self, name: &str) -> rusqlite::Result<Vec<PasskeyRow>> {
        let mut query = self.conn.prepare(
            "SELECT id, name, label, cose, sign_count, created, used FROM passkeys
             WHERE name = ?1 ORDER BY created, rowid",
        )?;
        let rows = query.query_map(params![name], Self::passkey_of)?;
        rows.collect()
    }

    /// The passkey with credential id `id`, whoever's it is.
    ///
    /// # Errors
    /// When SQLite fails.
    pub fn passkey(&self, id: &[u8]) -> rusqlite::Result<Option<PasskeyRow>> {
        self.conn
            .query_row(
                "SELECT id, name, label, cose, sign_count, created, used FROM passkeys WHERE id = ?1",
                params![id],
                Self::passkey_of,
            )
            .optional()
    }

    /// Keep a new passkey.
    ///
    /// # Errors
    /// When SQLite fails, as for an id that is already kept.
    pub fn add_passkey(&self, key: &PasskeyRow) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT INTO passkeys (id, name, label, cose, sign_count, created, used)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, NULL)",
            params![
                key.id,
                key.name,
                key.label,
                key.cose,
                i64::from(key.sign_count),
                Self::stamp(key.created)
            ],
        )?;
        Ok(())
    }

    /// Count a use of passkey `id`: its new signature counter, at `now`.
    ///
    /// # Errors
    /// When SQLite fails.
    pub fn touch_passkey(&self, id: &[u8], sign_count: u32, now: u64) -> rusqlite::Result<()> {
        self.conn.execute(
            "UPDATE passkeys SET sign_count = ?2, used = ?3 WHERE id = ?1",
            params![id, i64::from(sign_count), Self::stamp(now)],
        )?;
        Ok(())
    }

    /// Remove `name`'s passkey `id`; whether it was theirs.
    ///
    /// # Errors
    /// When SQLite fails.
    pub fn remove_passkey(&self, name: &str, id: &[u8]) -> rusqlite::Result<bool> {
        Ok(self.conn.execute(
            "DELETE FROM passkeys WHERE name = ?1 AND id = ?2",
            params![name, id],
        )? > 0)
    }

    /// The handle `name`'s passkeys carry, if they have one.
    ///
    /// # Errors
    /// When SQLite fails.
    pub fn handle(&self, name: &str) -> rusqlite::Result<Option<Vec<u8>>> {
        self.conn
            .query_row(
                "SELECT handle FROM passkey_people WHERE name = ?1",
                params![name],
                |row| row.get(0),
            )
            .optional()
    }

    /// `name`'s handle, keeping `fresh` as it when they have none yet.
    ///
    /// # Errors
    /// When SQLite fails.
    pub fn handle_or(&self, name: &str, fresh: &[u8]) -> rusqlite::Result<Vec<u8>> {
        self.conn.execute(
            "INSERT OR IGNORE INTO passkey_people (name, handle) VALUES (?1, ?2)",
            params![name, fresh],
        )?;
        Ok(self.handle(name)?.unwrap_or_else(|| fresh.to_vec()))
    }
}
