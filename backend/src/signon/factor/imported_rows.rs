//! Factors carried over from another sign-in service or an older store. A
//! passkey made there keeps the name it was made for (`rp_id`) and the
//! handle it names its person by (`handle`), which may differ per name.
//! Both columns are empty for a passkey made here: it belongs to the name
//! the box was opened by, and its person's handle is in `passkey_people`.

use super::rows::{PasskeyRow, Rows};
use crate::signon::sql::SqlValue;

impl Rows<'_> {
    /// Add the two columns to a session file made before them.
    ///
    /// # Errors
    /// When the database fails.
    pub fn add_carried_columns(&self) -> anyhow::Result<()> {
        for (column, kind) in [("rp_id", "TEXT"), ("handle", "BLOB")] {
            let row = self.db().query_opt(
                "SELECT COUNT(*) FROM pragma_table_info('passkeys') WHERE name = ?1",
                &[SqlValue::text(column)],
            )?;
            let present = row.map_or(Ok(0), |row| row.int(0))?;
            if present == 0 {
                let sql = format!("ALTER TABLE passkeys ADD COLUMN {column} {kind}");
                self.db().execute_batch(&[&sql])?;
            }
        }
        Ok(())
    }

    /// Keep `key`, made for the name `rp_id` (for any name when empty),
    /// naming its person by `handle`; false when its id is kept already.
    ///
    /// # Errors
    /// When the database fails.
    pub fn carry_passkey(
        &self,
        key: &PasskeyRow,
        rp_id: Option<&str>,
        handle: Option<&[u8]>,
    ) -> anyhow::Result<bool> {
        let rp_id = rp_id.map_or(SqlValue::Null, SqlValue::text);
        let handle = handle.map_or(SqlValue::Null, SqlValue::blob);
        let added = self.db().execute(
            "INSERT OR IGNORE INTO passkeys
               (id, name, label, cose, sign_count, created, used, rp_id, handle)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            &[
                SqlValue::blob(key.id()),
                SqlValue::text(key.name()),
                SqlValue::text(key.label()),
                SqlValue::blob(key.cose()),
                SqlValue::Int(i64::from(key.sign_count())),
                SqlValue::Int(Self::stamp(key.created())),
                key.used()
                    .map_or(SqlValue::Null, |used| SqlValue::Int(Self::stamp(used))),
                rp_id,
                handle,
            ],
        )?;
        Ok(added == 1)
    }

    /// Keep `sealed` as `name`'s app, with `step` taken as used; false,
    /// changing nothing, when they have an app already.
    ///
    /// # Errors
    /// When the database fails.
    pub fn carry_app(
        &self,
        name: &str,
        sealed: &[u8],
        step: u64,
        now: u64,
    ) -> anyhow::Result<bool> {
        let added = self.db().execute(
            "INSERT OR IGNORE INTO totp (name, sealed, created, used_step)
             VALUES (?1, ?2, ?3, ?4)",
            &[
                SqlValue::text(name),
                SqlValue::blob(sealed),
                SqlValue::Int(Self::stamp(now)),
                SqlValue::Int(Self::stamp(step)),
            ],
        )?;
        Ok(added == 1)
    }

    /// The name passkey `id` was made for and the handle it names its
    /// person by, each empty for a passkey made here.
    ///
    /// # Errors
    /// When the database fails.
    pub fn carried(&self, id: &[u8]) -> anyhow::Result<(Option<String>, Option<Vec<u8>>)> {
        let row = self.db().query_opt(
            "SELECT rp_id, handle FROM passkeys WHERE id = ?1",
            &[SqlValue::blob(id)],
        )?;
        let Some(row) = row else {
            return Ok((None, None));
        };
        Ok((row.opt_text(0)?, row.opt_blob(1)?))
    }

    /// The handle passkey `id` names its person by: its own, else its
    /// person's.
    ///
    /// # Errors
    /// When the database fails.
    pub fn handle_of(&self, id: &[u8], name: &str) -> anyhow::Result<Option<Vec<u8>>> {
        match self.carried(id)?.1 {
            Some(own) => Ok(Some(own)),
            None => self.handle(name),
        }
    }

    /// Whether passkey `id` may be used on the name `rp_id`.
    ///
    /// # Errors
    /// When the database fails.
    pub fn serves(&self, id: &[u8], rp_id: &str) -> anyhow::Result<bool> {
        Ok(self.carried(id)?.0.is_none_or(|own| own == rp_id))
    }
}
