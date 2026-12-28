//! Browsers a person has signed in with, so that wrong passwords typed
//! elsewhere never keep them out of their own ([`super::throttle`]). Each
//! holds a random cookie, kept here as its SHA-256 beside the name. It
//! opens nothing: the password is asked for as ever.

use super::lifetime::Lifetime;
use super::service::Service;
use super::sql::SqlValue;
use super::store::Store;
use super::token::Token;

/// How many are kept.
#[derive(Debug, Clone, Copy)]
enum Kept {
    /// Browsers per person; a new one takes the place of the oldest.
    PerPerson,
}

impl Kept {
    fn count(self) -> i64 {
        match self {
            Self::PerPerson => 64,
        }
    }
}

impl Store {
    fn at(seconds: u64) -> SqlValue {
        SqlValue::Int(i64::try_from(seconds).unwrap_or(i64::MAX))
    }

    pub(super) fn create_known_browsers(&self) -> anyhow::Result<()> {
        self.db().execute_batch(&[
            "CREATE TABLE IF NOT EXISTS known_browsers (
               digest TEXT PRIMARY KEY, name TEXT NOT NULL, seen INTEGER NOT NULL)",
            "CREATE INDEX IF NOT EXISTS known_browsers_name ON known_browsers (name, seen)",
        ])
    }

    /// Whether `name` signed in with the browser holding `browser`, at
    /// `now` not too long ago.
    ///
    /// # Errors
    /// When the store fails.
    pub fn knows_browser(&self, browser: &Token, name: &str, now: u64) -> anyhow::Result<bool> {
        let row = self.db().query_opt(
            "SELECT 1 FROM known_browsers WHERE digest = ?1 AND name = ?2 AND seen > ?3",
            &[
                SqlValue::text(browser.digest()),
                SqlValue::text(name),
                Self::oldest(now),
            ],
        )?;
        Ok(row.is_some())
    }

    /// The last second a browser may have been seen in to be forgotten.
    fn oldest(now: u64) -> SqlValue {
        let kept = i64::try_from(Lifetime::KnownBrowser.seconds()).unwrap_or(i64::MAX);
        SqlValue::Int(i64::try_from(now).unwrap_or(i64::MAX).saturating_sub(kept))
    }

    /// Note that `name` signed in with the browser holding `browser`.
    ///
    /// # Errors
    /// When the store fails.
    pub fn know_browser(&self, browser: &Token, name: &str, now: u64) -> anyhow::Result<()> {
        self.db().execute(
            "INSERT OR REPLACE INTO known_browsers (digest, name, seen) VALUES (?1, ?2, ?3)",
            &[
                SqlValue::text(browser.digest()),
                SqlValue::text(name),
                Self::at(now),
            ],
        )?;
        self.db().execute(
            "DELETE FROM known_browsers WHERE name = ?1 AND digest NOT IN
               (SELECT digest FROM known_browsers WHERE name = ?1
                ORDER BY seen DESC, digest LIMIT ?2)",
            &[SqlValue::text(name), SqlValue::Int(Kept::PerPerson.count())],
        )?;
        Ok(())
    }

    /// Forget browsers nobody signed in with for a long time.
    ///
    /// # Errors
    /// When the store fails.
    pub fn forget_browsers(&self, now: u64) -> anyhow::Result<usize> {
        self.db().execute(
            "DELETE FROM known_browsers WHERE seen <= ?1",
            &[Self::oldest(now)],
        )
    }
}

impl Service {
    /// After `name` signed in: the cookie their browser should hold from
    /// now on. The one it sent, if it is theirs already, else a new one,
    /// never one someone else may have put there.
    pub fn greet_browser(&self, sent: Option<Token>, name: &str, now: u64) -> Option<Token> {
        let greeted = sent
            .filter(|browser| {
                self.store()
                    .knows_browser(browser, name, now)
                    .unwrap_or(false)
            })
            .map_or_else(|| Token::fresh(&crate::ring_crypto::RingCrypto), Ok)
            .and_then(|browser| {
                self.store().know_browser(&browser, name, now)?;
                Ok(browser)
            });
        greeted
            .inspect_err(|e| tracing::error!(error = %e, "remembering a browser"))
            .ok()
    }
}
