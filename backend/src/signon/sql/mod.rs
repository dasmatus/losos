//! A tiny SQL layer over rqlite (SQLite over HTTP), where LosOS Login keeps
//! everything, and over tables open in this process: the older files the
//! imports read, and the tests' own. Rows and statements use [`SqlValue`],
//! so the rest of LosOS Login does not care which.

pub mod access;
pub mod http;
mod json;
mod row;
pub mod rqlite;
mod tls;
mod value;

#[cfg(test)]
mod access_tests;
#[cfg(test)]
pub(crate) mod mock;
#[cfg(test)]
mod mock_sql;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tls_tests;

pub use access::RqliteAt;
pub use row::SqlRow;
pub use value::SqlValue;

use losos_db::{Connection, ParamsFromIter, Value};
use rqlite::RqliteClient;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// A database: an rqlite node, or tables open in this process.
pub enum SqlDb {
    Local(Mutex<Connection>),
    Rqlite(RqliteClient),
}

impl SqlDb {
    /// Tables that live only as long as this does.
    ///
    /// # Errors
    /// The engine's.
    pub fn memory() -> anyhow::Result<Self> {
        Ok(Self::local(Connection::open_in_memory()?))
    }

    pub(crate) fn local(conn: Connection) -> Self {
        Self::Local(Mutex::new(conn))
    }

    /// # Errors
    /// When the node's URL is not an `https://` one.
    pub fn open_rqlite(access: &RqliteAt) -> anyhow::Result<Self> {
        Ok(Self::Rqlite(RqliteClient::new(access)?))
    }

    fn hold(conn: &Mutex<Connection>) -> MutexGuard<'_, Connection> {
        conn.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn values(params: &[SqlValue]) -> ParamsFromIter<impl Iterator<Item = Value> + '_> {
        ParamsFromIter::new(params.iter().map(Value::from))
    }

    /// Run several statements in order (atomically on rqlite).
    /// # Errors
    /// When any statement fails.
    pub fn execute_batch(&self, statements: &[&str]) -> anyhow::Result<()> {
        match self {
            Self::Local(conn) => {
                let conn = Self::hold(conn);
                for sql in statements {
                    conn.execute_batch(sql)?;
                }
                Ok(())
            }
            Self::Rqlite(client) => client.execute_batch(statements),
        }
    }

    /// # Errors
    /// When the statement fails.
    pub fn execute(&self, sql: &str, params: &[SqlValue]) -> anyhow::Result<usize> {
        match self {
            Self::Local(conn) => Ok(Self::hold(conn).execute(sql, Self::values(params))?),
            Self::Rqlite(client) => client.execute(sql, params),
        }
    }

    /// # Errors
    /// When the query fails.
    pub fn query(&self, sql: &str, params: &[SqlValue]) -> anyhow::Result<Vec<SqlRow>> {
        match self {
            Self::Local(conn) => {
                let conn = Self::hold(conn);
                let mut statement = conn.prepare(sql)?;
                let columns = statement.column_count();
                let mut rows = statement.query(Self::values(params))?;
                let mut out = Vec::new();
                while let Some(row) = rows.advance()? {
                    let values = (0..columns)
                        .map(|index| row.get::<_, Value>(index).map(SqlValue::from))
                        .collect::<losos_db::Result<_>>()?;
                    out.push(SqlRow::from_values(values));
                }
                Ok(out)
            }
            Self::Rqlite(client) => client.query(sql, params),
        }
    }

    /// # Errors
    /// When the query fails.
    pub fn query_opt(&self, sql: &str, params: &[SqlValue]) -> anyhow::Result<Option<SqlRow>> {
        Ok(self.query(sql, params)?.into_iter().next())
    }

    /// Run statements atomically; returns each statement's rows affected.
    /// # Errors
    /// When any statement fails.
    pub fn transaction(&self, statements: &[(&str, Vec<SqlValue>)]) -> anyhow::Result<Vec<usize>> {
        match self {
            Self::Local(conn) => {
                let mut conn = Self::hold(conn);
                let tx = conn.write()?;
                let mut out = Vec::with_capacity(statements.len());
                for (sql, params) in statements {
                    out.push(tx.execute(sql, Self::values(params))?);
                }
                tx.commit()?;
                Ok(out)
            }
            Self::Rqlite(client) => client.transaction(statements),
        }
    }
}
