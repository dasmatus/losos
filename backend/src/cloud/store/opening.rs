//! Opening the store: to serve and change it, or only to read it.

use super::{now_micros, Result, Store, SCHEMA};
use crate::cloud::tables::Tables;
use losos_db::{params, Connection, OptionalExtension};
use std::path::Path;
use std::sync::atomic::AtomicU64;
use std::sync::Mutex;
use std::time::Duration;

impl Store {
    /// Open (or create) the store under `root`, its tables in
    /// `<root>/cloud.db`.
    pub(crate) fn open(root: &Path) -> Result<Store> {
        Self::open_waiting(root, Duration::from_secs(10))
    }

    /// [`Store::open`] for a background job, which waits up to `wait` for
    /// the server's writes (its start-up after a boot can hold the tables
    /// for a while on a slow box) rather than failing on locked ones.
    /// # Errors
    /// A path that is not there or not allowed, or a database or disk error.
    pub fn open_waiting(root: &Path, wait: Duration) -> Result<Store> {
        std::fs::create_dir_all(root)?;
        let tables = Tables::change(&root.join("cloud.db"), wait)?;
        tables.pragma_update("synchronous", "NORMAL")?;
        tables.pragma_update("foreign_keys", "ON")?;
        tables.execute_batch(SCHEMA)?;
        Self::name_instance(&tables)?;
        Self::with_tables(root, tables)
    }

    /// Open the store another process serves, changing nothing.
    /// # Errors
    /// No store there yet, or a database error.
    pub(crate) fn read(root: &Path) -> Result<Store> {
        Self::with_tables(root, Tables::read(&root.join("cloud.db"))?)
    }

    /// Give a new store its instance id. The server and the photo pass may
    /// both find none on a box's first start; the first to write one wins.
    fn name_instance(tables: &Connection) -> Result<()> {
        let named = "SELECT 1 FROM meta WHERE key = 'instance'";
        if tables
            .query_row(named, [], |row| row.get::<_, i64>(0))
            .optional()?
            .is_none()
        {
            let id = format!("oc{}", crate::cloud::util::random_token(10).to_lowercase());
            tables.execute(
                "INSERT INTO meta (key, value) VALUES ('instance', ?1) ON CONFLICT DO NOTHING",
                params![id],
            )?;
        }
        Ok(())
    }

    fn with_tables(root: &Path, tables: Connection) -> Result<Store> {
        let instance =
            tables.query_row("SELECT value FROM meta WHERE key = 'instance'", [], |row| {
                row.get(0)
            })?;
        Ok(Store {
            root: root.to_path_buf(),
            db: Mutex::new(tables),
            instance,
            etags: AtomicU64::new(now_micros()),
        })
    }
}
