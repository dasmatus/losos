//! Second factors as `losos-login` keeps them ([`crate::signon::factor`]),
//! read through the same Rust as the service writes them with, from its
//! rqlite node. lososd reads them for the rules and the account pane, and
//! removes them all for an administrator's reset; it never needs a secret
//! and never opens a file of the service's.

use super::Factors;
use crate::signon::factor::rows::Rows;
use crate::signon::sql::{RqliteAt, SqlDb};

/// `losos-login`'s factor store.
pub(super) enum OwnStore {
    /// Nobody signs in on this box, so nobody has a second factor.
    Nobody,
    Rqlite(SqlDb),
    /// People sign in, but nothing says how to open the store.
    Unusable(String),
}

impl OwnStore {
    pub(super) fn rqlite(access: &RqliteAt) -> anyhow::Result<OwnStore> {
        Ok(OwnStore::Rqlite(SqlDb::open_rqlite(access)?))
    }

    /// `name`'s factors.
    ///
    /// # Errors
    /// When the store cannot be read: not the same as having none.
    pub(super) fn factors(&self, name: &str) -> anyhow::Result<Factors> {
        let summary = match self {
            OwnStore::Nobody => return Ok(Factors::default()),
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
            OwnStore::Nobody => Ok(()),
            OwnStore::Rqlite(db) => Rows::new(db).remove_all(name).map_err(failed),
            OwnStore::Unusable(why) => Err(failed(anyhow::anyhow!("{why}"))),
        }
    }
}
