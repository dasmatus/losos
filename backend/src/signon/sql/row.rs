//! One result row with typed getters over [`super::SqlValue`] columns.

use super::SqlValue;
use anyhow::bail;

/// One result row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SqlRow(Vec<SqlValue>);

impl SqlRow {
    pub(crate) fn from_values(values: Vec<SqlValue>) -> Self {
        Self(values)
    }

    /// Reads a required text column.
    ///
    /// # Errors
    /// When the column is missing, null or another type.
    pub fn text(&self, index: usize) -> anyhow::Result<String> {
        match self.0.get(index) {
            Some(SqlValue::Text(text)) => Ok(text.clone()),
            Some(other) => bail!("column {index} is not text: {other:?}"),
            None => bail!("column {index} is missing"),
        }
    }

    /// Reads an optional text column.
    ///
    /// # Errors
    /// When the column is missing or another type.
    pub fn opt_text(&self, index: usize) -> anyhow::Result<Option<String>> {
        match self.0.get(index) {
            Some(SqlValue::Null) => Ok(None),
            Some(SqlValue::Text(text)) => Ok(Some(text.clone())),
            Some(other) => bail!("column {index} is not optional text: {other:?}"),
            None => bail!("column {index} is missing"),
        }
    }

    /// Reads a required integer column.
    ///
    /// # Errors
    /// When the column is missing, null or another type.
    pub fn int(&self, index: usize) -> anyhow::Result<i64> {
        match self.0.get(index) {
            Some(SqlValue::Int(number)) => Ok(*number),
            Some(other) => bail!("column {index} is not an integer: {other:?}"),
            None => bail!("column {index} is missing"),
        }
    }

    /// Reads an optional integer column.
    ///
    /// # Errors
    /// When the column is missing or another type.
    pub fn opt_int(&self, index: usize) -> anyhow::Result<Option<i64>> {
        match self.0.get(index) {
            Some(SqlValue::Null) => Ok(None),
            Some(SqlValue::Int(number)) => Ok(Some(*number)),
            Some(other) => bail!("column {index} is not an optional integer: {other:?}"),
            None => bail!("column {index} is missing"),
        }
    }

    /// Reads a required boolean as an integer.
    ///
    /// # Errors
    /// When the column is missing, null or not an integer.
    pub fn bool(&self, index: usize) -> anyhow::Result<bool> {
        Ok(self.int(index)? != 0)
    }

    /// Reads a required blob column.
    ///
    /// # Errors
    /// When the column is missing, null or another type.
    pub fn blob(&self, index: usize) -> anyhow::Result<Vec<u8>> {
        match self.0.get(index) {
            Some(SqlValue::Blob(bytes)) => Ok(bytes.clone()),
            Some(other) => bail!("column {index} is not a blob: {other:?}"),
            None => bail!("column {index} is missing"),
        }
    }

    /// Reads an optional blob column.
    ///
    /// # Errors
    /// When the column is missing or another type.
    pub fn opt_blob(&self, index: usize) -> anyhow::Result<Option<Vec<u8>>> {
        match self.0.get(index) {
            Some(SqlValue::Null) => Ok(None),
            Some(SqlValue::Blob(bytes)) => Ok(Some(bytes.clone())),
            Some(other) => bail!("column {index} is not an optional blob: {other:?}"),
            None => bail!("column {index} is missing"),
        }
    }
}
