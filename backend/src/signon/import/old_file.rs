//! The session file LosOS Login kept second factors in before rqlite. It
//! is only read: every factor in it that the new store misses is carried
//! over. One the new store has already stays, so an app or a passkey added
//! since is not replaced, unless the file's app is the newer of the two: a
//! box could go back to the file for a while.

use super::old_tables::OldTables;
use super::report::Counts;
use crate::signon::factor::rows::Rows;
use crate::signon::factor::seal::SealKey;
use crate::signon::sql::SqlDb;
use std::path::Path;
use tempfile::TempDir;

/// What a run found, carried and left behind.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(unreadable), copy(apps, passkeys))]
pub struct OldReport {
    apps: Counts,
    passkeys: Counts,
    /// Apps this box's key does not open: nobody could use one again.
    unreadable: u64,
}

/// The file, as a copy of its own.
pub struct OldFile {
    db: SqlDb,
    _folder: TempDir,
}

impl OldFile {
    /// Open the file at `path`, never made and never written.
    ///
    /// # Errors
    /// When the file is missing or cannot be read.
    pub fn open(path: &Path) -> anyhow::Result<OldFile> {
        let (conn, folder) = OldTables::open(path)?.into_parts();
        Ok(OldFile {
            db: SqlDb::local(conn),
            _folder: folder,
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
        *report.apps.found_mut() += 1;
        if seal.open(name, app.sealed()).is_none() {
            report.unreadable += 1;
            return Ok(());
        }
        let kept = rows.app(name)?;
        if kept.is_some_and(|kept| kept.created() < app.created()) {
            // Cut off after this, the next run still finds it in the file.
            rows.remove_app(name)?;
        }
        let step = app.used_step().unwrap_or(0);
        if rows.carry_app(name, app.sealed(), step, app.created())? {
            *report.apps.carried_mut() += 1;
        } else {
            *report.apps.present_mut() += 1;
        }
        Ok(())
    }

    /// Each passkey takes its old handle along: its person may have a new
    /// one by now, and the passkey keeps answering with the old.
    fn passkeys(&self, name: &str, rows: &Rows<'_>, report: &mut OldReport) -> anyhow::Result<()> {
        let old = Rows::new(&self.db);
        for key in old.passkeys(name)? {
            *report.passkeys.found_mut() += 1;
            let (rp_id, _) = old.carried(key.id())?;
            let handle = old.handle_of(key.id(), name)?;
            if rows.carry_passkey(&key, rp_id.as_deref(), handle.as_deref())? {
                *report.passkeys.carried_mut() += 1;
            } else {
                *report.passkeys.present_mut() += 1;
            }
        }
        Ok(())
    }
}
