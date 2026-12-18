//! Second factors as `losos-login` keeps them ([`crate::signon::factor`]),
//! read through the same Rust as the service writes them with, from its
//! session file. lososd reads them for the rules and the account pane, and
//! removes them all for an administrator's reset; it never needs a secret.

use super::sqlite_file::SqliteFile;
use super::{Factors, SignIn};
use crate::signon::factor::rows::Rows;

/// `losos-login`'s session file.
pub struct OwnStore {
    file: SqliteFile,
}

impl OwnStore {
    #[must_use]
    pub fn new(file: SqliteFile) -> OwnStore {
        OwnStore { file }
    }

    /// `name`'s factors; none before `losos-login` made its file.
    #[must_use]
    pub fn factors(&self, name: &str) -> Factors {
        // Read-write: a read-only connection cannot open a WAL file whose
        // shared-memory file is missing.
        let summary = self
            .file
            .open(true)
            .and_then(|conn| Rows::new(&conn).summary(name).ok());
        self.file.give_back();
        let summary = summary.unwrap_or_default();
        Factors {
            app: summary.app,
            passkeys: summary.passkeys,
            service: SignIn::LososLogin,
        }
    }

    /// Remove every factor of `name`.
    ///
    /// # Errors
    /// When the file cannot be written.
    pub fn reset(&self, name: &str) -> anyhow::Result<()> {
        let done = match self.file.open(true) {
            Some(conn) => Rows::new(&conn)
                .remove_all(name)
                .map_err(|e| anyhow::anyhow!("removing {name}'s second factors: {e}")),
            None => Ok(()),
        };
        self.file.give_back();
        done
    }
}
