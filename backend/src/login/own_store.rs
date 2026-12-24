//! Second factors as `losos-login` keeps them ([`crate::signon::factor`]),
//! read through the same Rust as the service writes them with, from its
//! session file or an rqlite node. lososd reads them for the rules and the
//! account pane, and removes them all for an administrator's reset; it
//! never needs a secret.

use super::sqlite_file::SqliteFile;
use super::Factors;
use crate::signon::factor::rows::Rows;
use crate::signon::sql::{RqliteAt, SqlDb};

/// `losos-login`'s factor store.
pub(super) enum OwnStore {
    File(SqliteFile),
    Rqlite(SqlDb),
    /// rqlite was asked for in a way nothing can open. Never the old
    /// session file instead: its factors are out of date.
    Unusable(String),
}

impl OwnStore {
    #[must_use]
    pub(super) fn new(file: SqliteFile) -> OwnStore {
        OwnStore::File(file)
    }

    pub(super) fn rqlite(access: &RqliteAt) -> anyhow::Result<OwnStore> {
        Ok(OwnStore::Rqlite(SqlDb::open_rqlite(access)?))
    }

    /// `name`'s factors; none before `losos-login` made its file.
    ///
    /// # Errors
    /// When the store cannot be read: not the same as having none.
    pub(super) fn factors(&self, name: &str) -> anyhow::Result<Factors> {
        let summary = match self {
            OwnStore::File(file) if !file.path().exists() => return Ok(Factors::default()),
            OwnStore::File(file) => {
                // Read-write: a read-only connection cannot open a WAL file whose
                // shared-memory file is missing.
                let conn = file.open(true);
                let summary =
                    conn.map(|conn| Rows::new(&SqlDb::from_connection(conn)).summary(name));
                file.give_back();
                summary.ok_or_else(|| anyhow::anyhow!("LosOS Login's file did not open"))??
            }
            OwnStore::Rqlite(db) => Rows::new(db).summary(name)?,
            OwnStore::Unusable(why) => anyhow::bail!("{why}"),
        };
        Ok(Factors {
            app: summary.app,
            passkeys: summary.passkeys,
        })
    }

    /// Remove every factor of `name`.
    ///
    /// # Errors
    /// When the store cannot be written.
    pub(super) fn reset(&self, name: &str) -> anyhow::Result<()> {
        let failed = |e: anyhow::Error| anyhow::anyhow!("removing {name}'s second factors: {e}");
        match self {
            OwnStore::File(file) => {
                let done = match file.open(true) {
                    Some(conn) => {
                        let db = SqlDb::from_connection(conn);
                        Rows::new(&db).remove_all(name).map_err(failed)
                    }
                    None => Ok(()),
                };
                file.give_back();
                done
            }
            OwnStore::Rqlite(db) => Rows::new(db).remove_all(name).map_err(failed),
            OwnStore::Unusable(why) => Err(failed(anyhow::anyhow!("{why}"))),
        }
    }
}
