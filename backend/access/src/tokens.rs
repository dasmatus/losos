//! The token file, `tokens.json`, its lock and its random numbers around
//! the rules in `losos-access-core`. Only the SHA-256 of a token is kept.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use losos_access_core::path::CallPath;
use losos_access_core::tokens::{BackupsRoute, Client, Limit, Presented, TokenBook, TokenRefusal};
pub use losos_access_core::tokens::{NewToken, Scope, TokenRecord, TokenView};

use crate::envelope::Refusal;
use crate::keys::{write_private, Keyring};

pub const MAX_TOKENS: usize = Limit::Tokens.count();
pub const MAX_NAME_CHARS: usize = Limit::NameChars.count();

/// Why a token was refused, or why the file failed.
#[derive(Debug, thiserror::Error)]
pub enum TokenError {
    /// The request is wrong: the web UI shows the sentence (400).
    #[error("{0}")]
    Invalid(String),
    /// [`MAX_TOKENS`] already (409).
    #[error("{}", TokenRefusal::Full)]
    Full,
    /// No token with that id (404).
    #[error("{}", TokenRefusal::NotFound)]
    NotFound,
    #[error("{what}: {source}")]
    Io {
        what: String,
        #[source]
        source: std::io::Error,
    },
}

impl From<TokenRefusal> for TokenError {
    fn from(refusal: TokenRefusal) -> TokenError {
        match refusal {
            TokenRefusal::Invalid(sentence) => TokenError::Invalid(sentence),
            TokenRefusal::Full => TokenError::Full,
            TokenRefusal::NotFound => TokenError::NotFound,
        }
    }
}

/// The token file, `tokens.json`. One lock around every read-modify-write.
pub struct Tokens {
    path: PathBuf,
    lock: Mutex<()>,
}

impl Tokens {
    pub fn new(path: impl Into<PathBuf>) -> Tokens {
        Tokens {
            path: path.into(),
            lock: Mutex::new(()),
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The lock, whether or not a panic poisoned it.
    fn held(&self) -> MutexGuard<'_, ()> {
        self.lock.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn read(&self) -> Result<TokenBook, TokenError> {
        match std::fs::read(&self.path) {
            Ok(bytes) => serde_json::from_slice::<Vec<TokenRecord>>(&bytes)
                .map(TokenBook::from)
                .map_err(|e| TokenError::Io {
                    what: format!("reading {}", self.path.display()),
                    source: std::io::Error::new(std::io::ErrorKind::InvalidData, e),
                }),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(TokenBook::default()),
            Err(source) => Err(TokenError::Io {
                what: format!("reading {}", self.path.display()),
                source,
            }),
        }
    }

    fn write(&self, book: &TokenBook) -> Result<(), TokenError> {
        let bytes = serde_json::to_vec_pretty(book.records()).expect("records serialise");
        write_private(&self.path, &bytes).map_err(|source| TokenError::Io {
            what: format!("writing {}", self.path.display()),
            source,
        })
    }

    /// Every token, oldest first, without hashes.
    ///
    /// # Errors
    /// Why the token was refused, or why the store failed.
    pub fn list(&self) -> Result<Vec<TokenView>, TokenError> {
        let _held = self.held();
        Ok(self.read()?.views())
    }

    /// Make a token bound to `fingerprint`, which must be in `ring`. Answers
    /// the token itself, the only time it exists outside the caller.
    ///
    /// # Errors
    /// Why the token was refused, or why the store failed.
    pub fn create(
        &self,
        ring: &Keyring,
        new: &NewToken<'_>,
        now: i64,
    ) -> Result<(String, TokenView), TokenError> {
        let seeded = ring
            .get(new.fingerprint())
            .map(|key| key.fingerprint().as_str());
        let wanted = new.check(seeded)?;
        let _held = self.held();
        let mut book = self.read()?;
        let made = book.mint(&wanted, now, &mut rand::rng())?;
        self.write(&book)?;
        Ok(made)
    }

    /// Remove the token `id`.
    ///
    /// # Errors
    /// Why the token was refused, or why the store failed.
    pub fn revoke(&self, id: &str) -> Result<(), TokenError> {
        let _held = self.held();
        let mut book = self.read()?;
        book.revoke(id)?;
        self.write(&book)
    }

    /// The token's record when it is known, live, bound to `signer` and its
    /// scope allows `method`. Every failure but scope is the same
    /// [`Refusal::Token`], so a caller learns nothing of which part failed.
    /// # Errors
    /// Why the token was refused, or why the store failed.
    pub fn authenticate(
        &self,
        token: &str,
        signer: &str,
        method: &str,
        now: i64,
    ) -> Result<TokenView, Refusal> {
        let presented = Presented::read(token).ok_or(Refusal::Token)?;
        let _held = self.held();
        let mut book = self.read().map_err(|_| Refusal::Token)?;
        let admitted = book.authenticate(&presented, signer, method, now)?;
        if admitted.touched() {
            // A failed write costs a stale "last used", not the call.
            let _ = self.write(&book);
        }
        Ok(admitted.into_view())
    }
}

/// Is `path` one a token may reach, under one of `allowed` and none of
/// `forbidden` ([`CallPath::allowed`])?
#[must_use]
pub fn path_allowed(path: &str, allowed: &[&str], forbidden: &[&str]) -> bool {
    CallPath::new(path).allowed(allowed, forbidden)
}

/// The OAuth client the LosOS companion signs in as.
pub const COMPANION_CLIENT_ID: &str = Client::Companion.id();

/// The OAuth client LosOS Desktop's backups sign in as.
pub const BACKUPS_CLIENT_ID: &str = Client::Backups.id();

/// The OAuth client the terminal signs in as.
pub const TUI_CLIENT_ID: &str = Client::Terminal.id();

/// The one route a backups token reaches.
pub const BACKUPS_ROUTE: &str = BackupsRoute::path();

/// May a backups token make this call? Only the one `POST`.
#[must_use]
pub fn backups_route(method: &str, path: &str) -> bool {
    BackupsRoute::allows(method, path)
}

#[cfg(test)]
mod tests;
