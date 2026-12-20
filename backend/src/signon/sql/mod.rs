//! A tiny SQL layer over SQLite (`rusqlite`) or rqlite (SQLite over HTTP).
//! Rows and statements use [`SqlValue`], so the rest of LosOS Login does
//! not care which backend holds the data.

pub mod http;
mod json;
mod row;
pub mod rqlite;
mod value;

#[cfg(test)]
mod mock;
#[cfg(test)]
mod mock_sql;
#[cfg(test)]
mod tests;

pub use row::SqlRow;
pub use value::SqlValue;

use anyhow::bail;
use rqlite::RqliteClient;
use rusqlite::types::Value as SqliteValue;
use rusqlite::{params_from_iter, Connection};
use std::path::Path;
use std::sync::{Mutex, MutexGuard};

/// A database: local SQLite or a remote rqlite node.
pub enum SqlDb {
    Sqlite(Mutex<Connection>),
    Rqlite(RqliteClient),
}

impl SqlDb {
    /// # Errors
    /// When SQLite cannot open the file.
    pub fn open_sqlite(path: &Path) -> anyhow::Result<Self> {
        Ok(Self::Sqlite(Mutex::new(Connection::open(path)?)))
    }

    /// # Errors
    /// When SQLite cannot open an in-memory database.
    pub fn memory_sqlite() -> anyhow::Result<Self> {
        Ok(Self::Sqlite(Mutex::new(Connection::open_in_memory()?)))
    }

    pub(crate) fn from_connection(conn: Connection) -> Self {
        Self::Sqlite(Mutex::new(conn))
    }

    /// # Errors
    /// When `url` is not an `http://` URL.
    pub fn open_rqlite(url: &str) -> anyhow::Result<Self> {
        Ok(Self::Rqlite(RqliteClient::new(url)?))
    }

    #[must_use]
    pub fn is_rqlite(&self) -> bool {
        matches!(self, Self::Rqlite(_))
    }

    fn guard(&self) -> anyhow::Result<MutexGuard<'_, Connection>> {
        match self {
            Self::Sqlite(lock) => Ok(lock
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)),
            Self::Rqlite(_) => bail!("SQLite connection requested from rqlite"),
        }
    }

    /// Run several statements in order (atomically on rqlite).
    /// # Errors
    /// When any statement fails.
    pub fn execute_batch(&self, statements: &[&str]) -> anyhow::Result<()> {
        match self {
            Self::Sqlite(_) => {
                let conn = self.guard()?;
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
            Self::Sqlite(_) => {
                let conn = self.guard()?;
                Ok(conn.execute(sql, params_from_iter(to_sqlite(params)))?)
            }
            Self::Rqlite(client) => client.execute(sql, params),
        }
    }

    /// # Errors
    /// When the query fails.
    pub fn query(&self, sql: &str, params: &[SqlValue]) -> anyhow::Result<Vec<SqlRow>> {
        match self {
            Self::Sqlite(_) => {
                let conn = self.guard()?;
                let mut statement = conn.prepare(sql)?;
                let columns = statement.column_count();
                let mut rows = statement.query(params_from_iter(to_sqlite(params)))?;
                let mut out = Vec::new();
                while let Some(row) = rows.next()? {
                    let mut values = Vec::with_capacity(columns);
                    for index in 0..columns {
                        values.push(from_sqlite(row.get::<_, SqliteValue>(index)?));
                    }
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
            Self::Sqlite(_) => {
                let mut conn = self.guard()?;
                let tx = conn.transaction()?;
                let mut out = Vec::with_capacity(statements.len());
                for (sql, params) in statements {
                    out.push(tx.execute(sql, params_from_iter(to_sqlite(params)))?);
                }
                tx.commit()?;
                Ok(out)
            }
            Self::Rqlite(client) => client.transaction(statements),
        }
    }
}

fn to_sqlite(values: &[SqlValue]) -> Vec<SqliteValue> {
    values
        .iter()
        .map(|value| match value {
            SqlValue::Null => SqliteValue::Null,
            SqlValue::Int(number) => SqliteValue::Integer(*number),
            SqlValue::Text(text) => SqliteValue::Text(text.clone()),
            SqlValue::Blob(bytes) => SqliteValue::Blob(bytes.clone()),
        })
        .collect()
}

fn from_sqlite(value: SqliteValue) -> SqlValue {
    match value {
        SqliteValue::Null => SqlValue::Null,
        SqliteValue::Integer(number) => SqlValue::Int(number),
        SqliteValue::Real(number) => SqlValue::Text(number.to_string()),
        SqliteValue::Text(text) => SqlValue::Text(text),
        SqliteValue::Blob(bytes) => SqlValue::Blob(bytes),
    }
}
