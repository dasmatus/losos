//! Carrying the old session file over as the command line runs it: paths
//! in, counts out. Only people the box still has are carried.

use super::old_file::{OldFile, OldReport};
use crate::people::People;
use crate::signon::factor::rows::Rows;
use crate::signon::factor::seal::SealKey;
use crate::signon::sql::RqliteAt;
use crate::signon::store::Store;
use losos_people_core::person::Listed;
use std::path::PathBuf;

/// Where everything is.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(build)]
pub struct OldFiles {
    /// The people file lososd writes.
    people: PathBuf,
    /// The session file an older build kept, only read.
    sessions: PathBuf,
    /// The rqlite node LosOS Login keeps second factors in now.
    rqlite: RqliteAt,
    /// The key authenticator app secrets are sealed with, old and new.
    factor_key: PathBuf,
}

impl OldFiles {
    /// Carry everything over.
    ///
    /// # Errors
    /// When a file or the store cannot be read, or a row not written.
    pub fn run(&self) -> anyhow::Result<OldReport> {
        let names: Vec<String> = People::new(self.people.clone(), None)
            .list()?
            .into_iter()
            .map(Listed::into_name)
            .collect();
        if names.is_empty() {
            anyhow::bail!("there is nobody in {}", self.people.display());
        }
        let old = OldFile::open(&self.sessions)?;
        let seal = SealKey::load(&self.factor_key)?;
        let store = Store::rqlite(&self.rqlite)?;
        old.carry(&names, &seal, &Rows::new(store.db()))
    }
}
