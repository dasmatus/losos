//! How `losos-ci`'s file of tables is opened, taken over from an older
//! build and brought to this one's schema.

use super::Store;
use losos_db::{Connection, Open, TransactionBehavior};
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

/// Each step runs once, in order, inside one transaction with the version
/// bump. Never edit one that has shipped; add another.
#[derive(Clone, Copy)]
enum Migration {
    First,
}

impl Migration {
    fn all() -> [Migration; 1] {
        [Migration::First]
    }

    fn sql(self) -> &'static str {
        match self {
            Migration::First => {
                "
    CREATE TABLE runs (
        id            INTEGER PRIMARY KEY,
        owner         TEXT NOT NULL,
        repo          TEXT NOT NULL,
        private       INTEGER NOT NULL,
        workflow_file TEXT NOT NULL,
        workflow_name TEXT NOT NULL,
        workflow_text TEXT NOT NULL,
        number        INTEGER NOT NULL,
        event         TEXT NOT NULL,
        event_json    TEXT NOT NULL,
        sha           TEXT NOT NULL,
        git_ref       TEXT NOT NULL,
        title         TEXT NOT NULL,
        actor         TEXT NOT NULL,
        state         TEXT NOT NULL,
        message       TEXT NOT NULL DEFAULT '',
        created       INTEGER NOT NULL,
        started       INTEGER,
        finished      INTEGER
    );
    CREATE INDEX runs_repo ON runs (owner, repo, id);
    CREATE INDEX runs_state ON runs (state);
    CREATE TABLE jobs (
        id                INTEGER PRIMARY KEY,
        run_id            INTEGER NOT NULL REFERENCES runs(id) ON DELETE CASCADE,
        job_key           TEXT NOT NULL,
        name              TEXT NOT NULL,
        matrix_json       TEXT NOT NULL DEFAULT '{}',
        state             TEXT NOT NULL,
        placement         TEXT NOT NULL DEFAULT '',
        edge_id           TEXT,
        runner            TEXT NOT NULL DEFAULT '',
        exit_code         INTEGER,
        outputs_json      TEXT NOT NULL DEFAULT '{}',
        payload_json      TEXT NOT NULL DEFAULT 'null',
        continue_on_error INTEGER NOT NULL DEFAULT 0,
        log_len           INTEGER NOT NULL DEFAULT 0,
        created           INTEGER NOT NULL,
        started           INTEGER,
        finished          INTEGER
    );
    CREATE INDEX jobs_run ON jobs (run_id);
    CREATE INDEX jobs_state ON jobs (state);
    CREATE TABLE settings (
        key   TEXT PRIMARY KEY,
        value TEXT NOT NULL
    );
"
            }
        }
    }
}

impl Store {
    /// Opens (or makes) the file. One an older build kept with SQLite is
    /// taken over first. It is opened shared, so that a copy can be taken
    /// while the service runs.
    /// # Errors
    /// When the file cannot be taken over, opened or migrated.
    pub fn open(path: &Path) -> anyhow::Result<Store> {
        let open = Open::new().shared().wait(Duration::from_secs(5));
        open.carry(path)?;
        let conn = open.at(path)?;
        conn.pragma_update("journal_mode", "WAL")?;
        Self::migrate(conn)
    }

    #[cfg(test)]
    pub(crate) fn in_memory() -> anyhow::Result<Store> {
        Self::migrate(Connection::open_in_memory()?)
    }

    fn migrate(mut conn: Connection) -> anyhow::Result<Store> {
        conn.pragma_update("foreign_keys", true)?;
        let have: i64 = conn.pragma_query_value("user_version", |row| row.get(0))?;
        let have = usize::try_from(have).unwrap_or(0);
        for (index, step) in Migration::all().into_iter().enumerate().skip(have) {
            let change = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            change.execute_batch(step.sql())?;
            change.pragma_update("user_version", i64::try_from(index + 1)?)?;
            change.commit()?;
        }
        Ok(Store {
            conn: Mutex::new(conn),
        })
    }
}
