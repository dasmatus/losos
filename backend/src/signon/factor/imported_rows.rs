//! Factors carried over from another sign-in service. A passkey made
//! there keeps the name it was made for (`rp_id`) and the handle it names
//! its person by (`handle`), which may differ per name. Both columns are
//! empty for a passkey made here: it belongs to the name the box was
//! opened by, and its person's handle is the one in `passkey_people`.

use super::rows::{PasskeyRow, Rows};
use rusqlite::{params, OptionalExtension};

impl Rows<'_> {
    /// Add the two columns to a session file made before them.
    ///
    /// # Errors
    /// When SQLite fails.
    pub fn add_carried_columns(&self) -> rusqlite::Result<()> {
        for (column, kind) in [("rp_id", "TEXT"), ("handle", "BLOB")] {
            let present: i64 = self.conn.query_row(
                "SELECT COUNT(*) FROM pragma_table_info('passkeys') WHERE name = ?1",
                params![column],
                |row| row.get(0),
            )?;
            if present == 0 {
                self.conn
                    .execute_batch(&format!("ALTER TABLE passkeys ADD COLUMN {column} {kind}"))?;
            }
        }
        Ok(())
    }

    /// Keep `key`, made for the name `rp_id`, naming its person by
    /// `handle`; false when a passkey with its id is kept already.
    ///
    /// # Errors
    /// When SQLite fails.
    pub fn carry_passkey(
        &self,
        key: &PasskeyRow,
        rp_id: &str,
        handle: Option<&[u8]>,
    ) -> rusqlite::Result<bool> {
        let added = self.conn.execute(
            "INSERT OR IGNORE INTO passkeys
               (id, name, label, cose, sign_count, created, used, rp_id, handle)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                key.id,
                key.name,
                key.label,
                key.cose,
                i64::from(key.sign_count),
                Self::stamp(key.created),
                key.used.map(Self::stamp),
                rp_id,
                handle
            ],
        )?;
        Ok(added == 1)
    }

    /// Keep `sealed` as `name`'s app, with `step` taken as used; false,
    /// changing nothing, when they have an app already.
    ///
    /// # Errors
    /// When SQLite fails.
    pub fn carry_app(
        &self,
        name: &str,
        sealed: &[u8],
        step: u64,
        now: u64,
    ) -> rusqlite::Result<bool> {
        let added = self.conn.execute(
            "INSERT OR IGNORE INTO totp (name, sealed, created, used_step) VALUES (?1, ?2, ?3, ?4)",
            params![name, sealed, Self::stamp(now), Self::stamp(step)],
        )?;
        Ok(added == 1)
    }

    /// The name passkey `id` was made for and the handle it names its
    /// person by, each empty for a passkey made here.
    ///
    /// # Errors
    /// When SQLite fails.
    pub fn carried(&self, id: &[u8]) -> rusqlite::Result<(Option<String>, Option<Vec<u8>>)> {
        Ok(self
            .conn
            .query_row(
                "SELECT rp_id, handle FROM passkeys WHERE id = ?1",
                params![id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?
            .unwrap_or((None, None)))
    }

    /// The handle passkey `id` names its person by: its own, else its
    /// person's.
    ///
    /// # Errors
    /// When SQLite fails.
    pub fn handle_of(&self, id: &[u8], name: &str) -> rusqlite::Result<Option<Vec<u8>>> {
        match self.carried(id)?.1 {
            Some(own) => Ok(Some(own)),
            None => self.handle(name),
        }
    }

    /// Whether passkey `id` may be used on the name `rp_id`.
    ///
    /// # Errors
    /// When SQLite fails.
    pub fn serves(&self, id: &[u8], rp_id: &str) -> rusqlite::Result<bool> {
        Ok(self.carried(id)?.0.is_none_or(|own| own == rp_id))
    }
}
