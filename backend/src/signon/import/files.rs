//! The import as the command line runs it: paths in, the report written
//! beside them. Every write to LosOS Login's session file happens in one
//! transaction, so a run that fails leaves it as it was.

use super::carry::Carry;
use super::report::Report;
use super::source::Source;
use crate::signon::factor::rows::Rows;
use crate::signon::factor::seal::SealKey;
use crate::signon::store::Store;
use std::path::PathBuf;

/// Where everything is.
#[derive(Debug, Clone)]
pub struct ImportFiles {
    /// Authelia's database, only read.
    pub authelia_db: PathBuf,
    /// The file holding Authelia's storage encryption key.
    pub authelia_key: PathBuf,
    /// LosOS Login's session file, where second factors are kept.
    pub sessions: PathBuf,
    /// LosOS Login's sealing key (made if missing).
    pub factor_key: PathBuf,
    /// Where the JSON report goes.
    pub report: PathBuf,
}

impl ImportFiles {
    /// Carry everything over at `now` and write the report.
    ///
    /// # Errors
    /// When a file cannot be read or written, or the key is wrong.
    pub fn run(&self, now: u64) -> anyhow::Result<Report> {
        let source = Source::open(&self.authelia_db)?;
        let material = std::fs::read(&self.authelia_key)?;
        let seal = SealKey::load(&self.factor_key)?;
        let carry = Carry::new(source, &material, seal, now)?;
        let store = Store::open(&self.sessions)?;
        let report = {
            let mut conn = store.lock();
            let transaction = conn.transaction()?;
            let report = carry.run(&Rows::new(&transaction))?;
            transaction.commit()?;
            report
        };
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
