//! The factor tables and a session's level, through the session store.

use super::factor::rows::Rows;
use super::rules::Level;
use super::sql::SqlValue;
use super::store::Store;
use super::token::Token;

impl Store {
    /// Run `work` on the factor tables.
    ///
    /// # Errors
    /// What `work` returns.
    pub fn rows<T>(&self, work: impl FnOnce(&Rows<'_>) -> anyhow::Result<T>) -> anyhow::Result<T> {
        work(&Rows::new(self.db()))
    }

    /// Raise the session behind `token` to `level`, after a second step
    /// or a factor added in it.
    ///
    /// # Errors
    /// When the store fails.
    pub fn raise(&self, token: &Token, level: Level) -> anyhow::Result<()> {
        self.db().execute(
            "UPDATE sessions SET level = ?2 WHERE digest = ?1",
            &[
                SqlValue::text(token.digest()),
                SqlValue::Int(i64::from(level.number())),
            ],
        )?;
        Ok(())
    }
}
