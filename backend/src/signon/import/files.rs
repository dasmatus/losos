//! The import as the command line runs it: paths in, the report written
//! beside them. A run that fails part way is run again, and what it carried
//! already stays as it is.

use super::carry::Carry;
use super::report::Report;
use super::source::Source;
use crate::signon::factor::rows::Rows;
use crate::signon::factor::seal::SealKey;
use crate::signon::sql::RqliteAt;
use crate::signon::store::Store;
use std::path::PathBuf;

/// Where everything is.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(get(authelia_db, authelia_key, factor_key, report), build)]
pub struct ImportFiles {
    /// Authelia's database, only read.
    authelia_db: PathBuf,
    /// The file holding Authelia's storage encryption key.
    authelia_key: PathBuf,
    /// The rqlite node LosOS Login keeps second factors in.
    rqlite: RqliteAt,
    /// LosOS Login's sealing key (made if missing).
    factor_key: PathBuf,
    /// Where the JSON report goes.
    report: PathBuf,
}

impl ImportFiles {
    /// Carry everything over at `now` and write the report.
    ///
    /// # Errors
    /// When a file or the node cannot be read or written, or the key is wrong.
    pub fn run(&self, now: u64) -> anyhow::Result<Report> {
        self.run_into(&Store::rqlite(&self.rqlite)?, now)
    }

    /// [`ImportFiles::run`] into a store that is open already.
    ///
    /// # Errors
    /// When a file or the store cannot be read or written, or the key is wrong.
    pub fn run_into(&self, store: &Store, now: u64) -> anyhow::Result<Report> {
        let source = Source::open(&self.authelia_db)?;
        let material = std::fs::read(&self.authelia_key)?;
        let seal = SealKey::load(&self.factor_key)?;
        let carry = Carry::new(source, &material, seal, now)?;
        let report = carry.run(&Rows::new(store.db()))?;
        self.write(&report)?;
        Ok(report)
    }

    /// Write `report` whole, through a file beside it renamed into place.
    fn write(&self, report: &Report) -> anyhow::Result<()> {
        let mut side = self.report.clone().into_os_string();
        side.push(".new");
        let side = PathBuf::from(side);
        std::fs::write(&side, serde_json::to_vec_pretty(report)?)?;
        std::fs::rename(&side, &self.report)?;
        Ok(())
    }
}
