//! A person's factors as a whole: what they have, for the rules and the
//! account pane, and removing all of them for someone who lost a phone.

use super::rows::{Rows, Summary};
use rusqlite::params;

impl Rows<'_> {
    /// What `name` has: whether an app, and their passkeys' labels.
    ///
    /// # Errors
    /// When SQLite fails.
    pub fn summary(&self, name: &str) -> rusqlite::Result<Summary> {
        let app = self.app(name)?.is_some();
        let passkeys = self
            .passkeys(name)?
            .into_iter()
            .map(|key| key.label)
            .collect();
        Ok(Summary { app, passkeys })
    }

    /// Whether `name` has any second factor.
    ///
    /// # Errors
    /// When SQLite fails.
    pub fn any(&self, name: &str) -> rusqlite::Result<bool> {
        let summary = self.summary(name)?;
        Ok(summary.app || !summary.passkeys.is_empty())
    }

    /// Remove every factor of `name` and their passkey handle.
    ///
    /// # Errors
    /// When SQLite fails.
    pub fn remove_all(&self, name: &str) -> rusqlite::Result<()> {
        for sql in [
            "DELETE FROM totp WHERE name = ?1",
            "DELETE FROM passkeys WHERE name = ?1",
            "DELETE FROM passkey_people WHERE name = ?1",
        ] {
            self.conn.execute(sql, params![name])?;
        }
        Ok(())
    }
}
