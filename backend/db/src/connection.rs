//! An open file of tables.

use crate::guard::Guard;
use crate::wait::Wait;
use crate::{
    Error, Open, Params, Result, Row, Statement, ToSql, Transaction, TransactionBehavior, Value,
};
use std::path::Path;
use std::time::Duration;

/// One connection. It may move between threads; a service that shares it
/// holds it in a `Mutex`.
pub struct Connection {
    inner: turso::Connection,
    /// Keeps SQLite out of a shared file as long as this is open.
    guard: Option<Guard>,
}

impl Connection {
    pub(crate) fn new(inner: turso::Connection) -> Self {
        Self { inner, guard: None }
    }

    pub(crate) fn guarded(mut self, guard: Option<Guard>) -> Self {
        self.guard = guard;
        self
    }

    /// Open the file at `path`, making it when missing.
    ///
    /// # Errors
    /// The engine's.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        Open::new().at(path.as_ref())
    }

    /// Tables that live only as long as the connection.
    ///
    /// # Errors
    /// The engine's.
    pub fn open_in_memory() -> Result<Self> {
        Open::new().at(Path::new(":memory:"))
    }

    /// # Errors
    /// A statement the engine cannot read.
    pub fn prepare(&self, sql: &str) -> Result<Statement<'_>> {
        Ok(Statement::new(Wait::on(self.inner.prepare(sql))?, sql))
    }

    /// [`Connection::prepare`], kept for the next time it is asked for.
    ///
    /// # Errors
    /// A statement the engine cannot read.
    pub fn prepare_cached(&self, sql: &str) -> Result<Statement<'_>> {
        Ok(Statement::new(
            Wait::on(self.inner.prepare_cached(sql))?,
            sql,
        ))
    }

    /// Run one statement, and count the rows it changed.
    ///
    /// # Errors
    /// The engine's, or a rule of the table's.
    pub fn execute(&self, sql: &str, values: impl Params) -> Result<usize> {
        self.prepare(sql)?.execute(values)
    }

    /// Run several statements, parted by semicolons.
    ///
    /// # Errors
    /// The first that fails; those before it stay done.
    pub fn execute_batch(&self, sql: &str) -> Result<()> {
        Ok(Wait::on(self.inner.execute_batch(sql))?)
    }

    /// The first row of an answer through `read`.
    ///
    /// # Errors
    /// [`crate::Error::QueryReturnedNoRows`] when there is none.
    pub fn query_row<Out>(
        &self,
        sql: &str,
        values: impl Params,
        read: impl FnOnce(&Row<'_>) -> Result<Out>,
    ) -> Result<Out> {
        self.prepare(sql)?.query_row(values, read)
    }

    /// Begin a transaction, undone unless committed.
    ///
    /// # Errors
    /// The engine's.
    pub fn transaction(&mut self) -> Result<Transaction<'_>> {
        Transaction::begin(self, TransactionBehavior::Deferred)
    }

    /// Begin a transaction that will write. One that reads first and only
    /// then writes fails at once if another process wrote in between.
    ///
    /// # Errors
    /// The engine's.
    pub fn write(&mut self) -> Result<Transaction<'_>> {
        Transaction::begin(self, TransactionBehavior::Immediate)
    }

    /// # Errors
    /// The engine's.
    pub fn transaction_with_behavior(
        &mut self,
        behavior: TransactionBehavior,
    ) -> Result<Transaction<'_>> {
        Transaction::begin(self, behavior)
    }

    /// Set a pragma. `name` and `value` are the program's own words.
    ///
    /// # Errors
    /// The engine's.
    pub fn pragma_update(&self, name: &str, value: impl ToSql) -> Result<()> {
        let value = match value.to_sql() {
            Value::Integer(number) => number.to_string(),
            Value::Text(word) => format!("'{}'", word.replace('\'', "''")),
            other => format!("{other:?}"),
        };
        self.prepare(&format!("PRAGMA {name} = {value}"))?
            .exists([])
            .map(drop)
    }

    /// Read a pragma's first row.
    ///
    /// # Errors
    /// The engine's.
    pub fn pragma_query_value<Out>(
        &self,
        name: &str,
        read: impl FnOnce(&Row<'_>) -> Result<Out>,
    ) -> Result<Out> {
        self.query_row(&format!("PRAGMA {name}"), [], read)
    }

    /// The key of the row added last.
    #[must_use]
    pub fn last_insert_rowid(&self) -> i64 {
        self.inner.last_insert_rowid()
    }

    /// How long a statement waits for another writer.
    ///
    /// # Errors
    /// The engine's.
    pub fn busy_timeout(&self, wait: Duration) -> Result<()> {
        Ok(self.inner.busy_timeout(wait)?)
    }

    /// Write everything to a new file at `to`. Only for a file nobody
    /// writes to: [`crate::Open::copy`] is for the others.
    ///
    /// # Errors
    /// The engine's, or a file that is there already.
    pub(crate) fn copy_to(&self, to: &Path) -> Result<()> {
        if to.exists() {
            return Err(Error::file(to, "there already"));
        }
        let name = to
            .to_str()
            .ok_or_else(|| Error::file(to, "the path is not UTF-8"))?;
        self.execute("VACUUM INTO ?1", [name]).map(drop)
    }

    /// Look through the whole file for damage.
    ///
    /// # Errors
    /// What is wrong with it, or the engine's.
    pub fn check(&self, path: &Path) -> Result<()> {
        let found: String = self.query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
        if found == "ok" {
            return Ok(());
        }
        Err(Error::file(path, found))
    }
}
