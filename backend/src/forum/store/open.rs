use super::{
    params, Connection, Error, Migration, Mutex, MutexGuard, OptionalExtension, Path, Result,
    Store, Text,
};
use losos_db::{Open, Transaction, TransactionBehavior};
use std::sync::PoisonError;
use std::time::Duration;

impl Store {
    /// Opens (or makes) the file and brings its schema up to date. A file an
    /// older build kept with SQLite is taken over first. It is opened shared
    /// so that the backup can copy it while the Forum runs.
    /// # Errors
    /// When the work it names fails; the error says why.
    pub fn open(path: &Path) -> Result<Store> {
        let open = Open::new().shared().wait(Duration::from_secs(5));
        open.carry(path)?;
        Store::init(open.at(path)?)
    }

    /// Begins changes that belong together, with the right to write.
    pub(super) fn begin(db: &mut Connection) -> Result<Transaction<'_>> {
        Ok(db.transaction_with_behavior(TransactionBehavior::Immediate)?)
    }

    /// A store that lives only as long as the process, for tests.
    #[cfg(test)]
    pub(crate) fn memory() -> Result<Store> {
        Store::init(Connection::open_in_memory()?)
    }

    pub(super) fn init(mut conn: Connection) -> Result<Store> {
        conn.execute_batch("PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON;")?;
        let have: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        let have = usize::try_from(have).unwrap_or(0);
        for (n, step) in Migration::all().into_iter().enumerate().skip(have) {
            let tx = Store::begin(&mut conn)?;
            tx.execute_batch(step.sql())?;
            tx.pragma_update("user_version", i64::try_from(n + 1).unwrap_or(0))?;
            tx.commit()?;
        }
        Ok(Store {
            conn: Mutex::new(conn),
        })
    }

    pub(super) fn db(&self) -> MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(PoisonError::into_inner)
    }

    // ── people ───────────────────────────────────────────────────────────

    /// Remembers a person LosOS Login named, and the name they go by.
    pub(crate) fn saw(&self, name: &str, display: &str) -> Result<()> {
        self.db().execute(
            "INSERT INTO people (name, display, seen) VALUES (?1, ?2, ?3)
             ON CONFLICT (name) DO UPDATE SET display = excluded.display, seen = excluded.seen",
            params![name, display, Text::now()],
        )?;
        Ok(())
    }

    /// Whether the forum has seen this person: a blog exists only for them.
    pub(crate) fn known(&self, name: &str) -> Result<bool> {
        Ok(self
            .db()
            .query_row("SELECT 1 FROM people WHERE name = ?1", [name], |_| Ok(()))
            .optional()?
            .is_some())
    }

    /// The name a person goes by, or their sign-in name.
    pub(crate) fn display(&self, name: &str) -> Result<String> {
        let display: Option<String> = self
            .db()
            .query_row("SELECT display FROM people WHERE name = ?1", [name], |r| {
                r.get(0)
            })
            .optional()?;
        Ok(display
            .filter(|d| !d.is_empty())
            .unwrap_or_else(|| name.to_string()))
    }

    /// The person's `ActivityPub` key pair (PEM), made by `make` the first
    /// time it is asked for and kept.
    pub(crate) fn keys(
        &self,
        name: &str,
        make: impl FnOnce() -> Result<(String, String)>,
    ) -> Result<(String, String)> {
        let db = self.db();
        let have: Option<(Option<String>, Option<String>)> = db
            .query_row(
                "SELECT public_pem, private_pem FROM people WHERE name = ?1",
                [name],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        match have {
            None => Err(Error::NotFound),
            Some((Some(public), Some(private))) => Ok((public, private)),
            Some(_) => {
                let (public, private) = make()?;
                db.execute(
                    "UPDATE people SET public_pem = ?2, private_pem = ?3 WHERE name = ?1",
                    params![name, public, private],
                )?;
                Ok((public, private))
            }
        }
    }

    // ── categories ───────────────────────────────────────────────────────
}
