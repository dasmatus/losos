//! How LosOS Cloud's two files of tables, `cloud.db` and `.mesh/mesh.db`,
//! are opened. The server, the photo pass and the look-up of who may see a
//! document (`office_rooms::Viewers`) have them open at the same time, and
//! the engine allows that only when each opens them shared.

use losos_db::{Connection, Open, Result, Transaction, TransactionBehavior};
use std::path::Path;
use std::time::Duration;

/// The way every process opens them.
pub(crate) struct Tables;

impl Tables {
    /// Open the file at `path` to change it, made with its folder when
    /// missing. A file an older build kept with SQLite is taken over first,
    /// once. Statements wait up to `wait` for another process's writes.
    pub(crate) fn change(path: &Path, wait: Duration) -> Result<Connection> {
        if let Some(folder) = path.parent() {
            // The engine names the missing file if this fails.
            let _ = std::fs::create_dir_all(folder);
        }
        let open = Open::new().shared().wait(wait);
        open.carry(path)?;
        let tables = open.at(path)?;
        tables.pragma_update("journal_mode", "WAL")?;
        Ok(tables)
    }

    /// Begin a change that belongs together. It takes the right to write at
    /// once: one that reads first and then writes is refused when another
    /// process wrote in between, however long it would wait.
    pub(crate) fn begin(tables: &mut Connection) -> Result<Transaction<'_>> {
        tables.transaction_with_behavior(TransactionBehavior::Immediate)
    }

    /// Open the file at `path` to read it. It must be there already. The
    /// engine may still make its own files beside it (`-wal`, `-tshm`).
    pub(crate) fn read(path: &Path) -> Result<Connection> {
        Open::new()
            .shared()
            .read_only()
            .wait(Duration::from_secs(10))
            .at(path)
    }
}

#[cfg(test)]
mod tests;
