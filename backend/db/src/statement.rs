//! A statement, ready to run with one set of values after another.

use crate::wait::Wait;
use crate::{Error, MappedRows, Params, Result, Row, Rows};
use std::marker::PhantomData;
use std::rc::Rc;

/// A prepared statement of one connection.
pub struct Statement<'conn> {
    inner: turso::Statement,
    names: Rc<[String]>,
    changes: bool,
    held: PhantomData<&'conn ()>,
}

impl Statement<'_> {
    pub(crate) fn new(inner: turso::Statement, sql: &str) -> Self {
        let verb = sql.split_whitespace().next().unwrap_or_default();
        let reads = ["SELECT", "WITH", "PRAGMA", "EXPLAIN", "VALUES"]
            .iter()
            .any(|word| verb.eq_ignore_ascii_case(word));
        Self {
            names: inner.column_names().into(),
            inner,
            changes: !reads,
            held: PhantomData,
        }
    }

    fn bind(values: impl Params) -> turso::params::Params {
        turso::params::Params::Positional(values.values().into_iter().map(Into::into).collect())
    }

    /// Run it, and count the rows it changed.
    ///
    /// # Errors
    /// The engine's, or a rule of the table's.
    pub fn execute(&mut self, values: impl Params) -> Result<usize> {
        let changed = Wait::on(self.inner.execute(Self::bind(values)))?;
        Ok(usize::try_from(changed).unwrap_or(usize::MAX))
    }

    /// Run it and read the answer row by row.
    ///
    /// # Errors
    /// The engine's.
    pub fn query(&mut self, values: impl Params) -> Result<Rows<'_>> {
        let inner = Wait::on(self.inner.query(Self::bind(values)))?;
        Ok(Rows {
            inner,
            names: Rc::clone(&self.names),
            changes: self.changes,
            statement: &mut self.inner,
            ended: false,
        })
    }

    /// Run it and put every row through `read`.
    ///
    /// # Errors
    /// The engine's; `read`'s come with its row.
    pub fn query_map<Out, Read>(
        &mut self,
        values: impl Params,
        read: Read,
    ) -> Result<MappedRows<'_, Read>>
    where
        Read: FnMut(&Row<'_>) -> Result<Out>,
    {
        Ok(MappedRows {
            rows: self.query(values)?,
            read,
        })
    }

    /// The first row through `read`.
    ///
    /// # Errors
    /// [`Error::QueryReturnedNoRows`] when there is none.
    pub fn query_row<Out>(
        &mut self,
        values: impl Params,
        read: impl FnOnce(&Row<'_>) -> Result<Out>,
    ) -> Result<Out> {
        let mut rows = self.query(values)?;
        let row = rows.advance()?.ok_or(Error::QueryReturnedNoRows)?;
        read(&row)
    }

    /// Whether there is any row.
    ///
    /// # Errors
    /// The engine's.
    pub fn exists(&mut self, values: impl Params) -> Result<bool> {
        Ok(self.query(values)?.advance()?.is_some())
    }

    /// The answer's columns.
    pub fn column_names(&self) -> impl Iterator<Item = &str> {
        self.names.iter().map(String::as_str)
    }

    #[must_use]
    pub fn column_count(&self) -> usize {
        self.names.len()
    }
}
