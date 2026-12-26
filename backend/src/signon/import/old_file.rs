//! The session file LosOS Login kept second factors in before rqlite. It
//! is only read: every factor in it that the new store misses is carried
//! over, and one the new store has already is never replaced, so an app or
//! a passkey added since stays as it is.

use super::report::Counts;
use crate::signon::factor::rows::Rows;
use crate::signon::factor::seal::SealKey;
use crate::signon::sql::SqlDb;
use rusqlite::{Connection, OpenFlags};
use std::path::Path;

/// What a run found, carried and left behind.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OldReport {
    pub apps: Counts,
    pub passkeys: Counts,
    /// Apps this box's key does not open: nobody could use one again.
    pub unreadable: u64,
}

/// The file.
pub struct OldFile {
    db: SqlDb,
}

impl OldFile {
    /// Open the file at `path`, never made and never written.
    ///
    /// # Errors
    /// When the file is missing or SQLite cannot open it.
    pub fn open(path: &Path) -> anyhow::Result<OldFile> {
        // Not read-only: such a connection cannot open a file that was not
        // closed cleanly. `query_only` refuses every write instead.
        let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX;
        let conn = Connection::open_with_flags(path, flags)?;
        conn.busy_timeout(std::time::Duration::from_secs(5))?;
        conn.pragma_update(None, "query_only", true)?;
        Ok(OldFile {
            db: SqlDb::from_connection(conn),
        })
    }

    /// Whether the file has factor tables: the first ones held sessions only.
    fn has_factors(&self) -> anyhow::Result<bool> {
        let row = self.db.query_opt(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table'
               AND name IN ('totp', 'passkeys', 'passkey_people')",
            &[],
        )?;
        Ok(row.map_or(Ok(0), |row| row.int(0))? == 3)
    }

    /// Carry what `names` have in the file into `rows`. An app `seal` does
    /// not open is left behind: it would ask for codes that are never right.
    ///
    /// # Errors
    /// When either database fails. Running it again picks up the rest.
    pub fn carry(
        &self,
        names: &[String],
        seal: &SealKey,
        rows: &Rows<'_>,
    ) -> anyhow::Result<OldReport> {
        let mut report = OldReport::default();
        if self.has_factors()? {
            for name in names {
                self.app(name, seal, rows, &mut report)?;
                self.passkeys(name, rows, &mut report)?;
            }
        }
        Ok(report)
    }

    fn app(
        &self,
        name: &str,
        seal: &SealKey,
        rows: &Rows<'_>,
        report: &mut OldReport,
    ) -> anyhow::Result<()> {
        let Some(app) = Rows::new(&self.db).app(name)? else {
            return Ok(());
        };
        report.apps.found += 1;
        if seal.open(name, &app.sealed).is_none() {
            report.unreadable += 1;
            return Ok(());
        }
        let step = app.used_step.unwrap_or(0);
        if rows.carry_app(name, &app.sealed, step, app.created)? {
            report.apps.carried += 1;
        } else {
            report.apps.present += 1;
        }
        Ok(())
    }

    /// Each passkey takes its old handle along: its person may have a new
    /// one by now, and the passkey keeps answering with the old.
    fn passkeys(&self, name: &str, rows: &Rows<'_>, report: &mut OldReport) -> anyhow::Result<()> {
        let old = Rows::new(&self.db);
        for key in old.passkeys(name)? {
            report.passkeys.found += 1;
            let (rp_id, _) = old.carried(&key.id)?;
            let handle = old.handle_of(&key.id, name)?;
            if rows.carry_passkey(&key, rp_id.as_deref(), handle.as_deref())? {
                report.passkeys.carried += 1;
            } else {
                report.passkeys.present += 1;
            }
        }
        Ok(())
    }
}
