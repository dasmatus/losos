//! The factor tables and a session's level, through the session file's
//! one connection.

use super::factor::rows::Rows;
use super::rules::Level;
use super::store::Store;
use super::token::Token;
use rusqlite::params;

impl Store {
    /// Run `work` on the factor tables.
    ///
    /// # Errors
    /// What `work` returns.
    pub fn rows<T>(
        &self,
        work: impl FnOnce(&Rows<'_>) -> rusqlite::Result<T>,
    ) -> anyhow::Result<T> {
        let conn = self.lock();
        Ok(work(&Rows::new(&conn))?)
    }

    /// Raise the session behind `token` to `level`, after a second step
    /// or a factor added in it.
    ///
    /// # Errors
    /// When SQLite fails.
    pub fn raise(&self, token: &Token, level: Level) -> anyhow::Result<()> {
        self.lock().execute(
            "UPDATE sessions SET level = ?2 WHERE digest = ?1",
            params![token.digest(), level.number()],
        )?;
        Ok(())
    }
}
