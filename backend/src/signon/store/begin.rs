//! Starting a session.

use super::super::rules::Level;
use super::super::sql::SqlValue;
use super::super::token::Token;
use super::Store;

impl Store {
    /// Begin a session for `name` and hand back its token.
    ///
    /// # Errors
    /// When there are no random bytes or the row cannot be written.
    pub fn begin(
        &self,
        name: &str,
        level: Level,
        remember: bool,
        now: u64,
    ) -> anyhow::Result<Token> {
        let token = Token::fresh(&crate::ring_crypto::RingCrypto)?;
        self.db.execute(
            "INSERT INTO sessions (digest, name, level, remember, created, seen)
             VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
            &[
                SqlValue::text(token.digest()),
                SqlValue::text(name),
                SqlValue::Int(i64::from(level.number())),
                SqlValue::from(remember),
                SqlValue::Int(Self::stamp(now)),
            ],
        )?;
        Ok(token)
    }
}
