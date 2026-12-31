//! Writing cells: one, or many in one step with the columns they need.

use super::columns::Columns;
use super::{table, Cell, Field, FieldKind, Store};
use crate::cloud::convert::Signed;
use losos_db::Value as Sql;
use losos_db::{params, Transaction};
use losos_workbook_core::requests::{CellInput, ColumnInput};
use serde_json::{json, Value};

#[cfg(test)]
mod tests;

/// What one write may carry.
enum CellLimit {
    PerWrite = 500,
    Rows = 1_000_000,
    Mdx = 1_048_576,
}

impl FieldKind {
    /// The value as the column keeps it. Null empties a cell of any kind.
    /// A formula is checked against the expression allowlist here, so a
    /// hostile spreadsheet cannot write SQL into a cell.
    fn keep(self, value: &Value, table: &str) -> Result<Value, String> {
        if value.is_null() {
            return Ok(Value::Null);
        }
        let kept = match self {
            Self::Number => match value {
                Value::Number(_) => value.clone(),
                Value::String(text) => Value::from(
                    text.parse::<f64>()
                        .map_err(|_| "not a number".to_string())?,
                ),
                _ => return Err("not a number".to_string()),
            },
            Self::Boolean => match value {
                Value::Bool(_) => value.clone(),
                Value::Number(number) => Value::Bool(number.as_f64().unwrap_or(0.0) != 0.0),
                Value::String(text) => Value::Bool(text == "true" || text == "1"),
                _ => return Err("not a boolean".to_string()),
            },
            Self::Any if value.is_number() => value.clone(),
            _ => match value {
                Value::String(_) => value.clone(),
                Value::Number(number) => Value::String(number.to_string()),
                Value::Bool(on) => Value::String(on.to_string()),
                _ => return Err("expected text".to_string()),
            },
        };
        let text = kept.as_str().unwrap_or_default();
        match self {
            Self::Formula if !text.starts_with('=') => {
                return Err("a formula must start with =".to_string());
            }
            Self::Formula | Self::Any if text.starts_with('=') => {
                losos_sheets_core::Formula::to_sql(text, table)?;
            }
            Self::Mdx if text.len() > CellLimit::Mdx as usize => {
                return Err("MDX cell is too large".to_string());
            }
            _ => {}
        }
        Ok(kept)
    }
}

impl Cell {
    /// Writes one cell; its row is made if it is not there.
    fn write(
        tx: &Transaction,
        sheet: &str,
        row: u64,
        field: &Field,
        value: &Value,
    ) -> Result<Self, String> {
        let table = table(sheet)?;
        if row == 0 || row > CellLimit::Rows as u64 {
            return Err("row out of range".to_string());
        }
        let raw = field.kind.keep(value, &table)?;
        tx.execute(
            &format!("INSERT OR IGNORE INTO \"{table}\" (\"_row\") VALUES (?1)"),
            params![row.signed()],
        )
        .map_err(|e| e.to_string())?;
        let column = &field.column;
        tx.execute(
            &format!("UPDATE \"{table}\" SET \"{column}\" = ?1 WHERE \"_row\" = ?2"),
            params![Self::sql(&raw)?, row.signed()],
        )
        .map_err(|e| e.to_string())?;
        if field.kind == FieldKind::Mdx {
            Self::write_mdx(tx, sheet, row, column, raw.as_str())?;
        }
        Ok(Self {
            row,
            field: field.id.clone(),
            value: raw.clone(),
            raw,
        })
    }

    fn write_mdx(
        tx: &Transaction,
        sheet: &str,
        row: u64,
        column: &str,
        source: Option<&str>,
    ) -> Result<(), String> {
        match source {
            Some(source) => tx.execute(
                "INSERT INTO mdx_docs (sheet, row, col, source) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT (sheet, row, col) DO UPDATE SET source = excluded.source",
                params![sheet, row.signed(), column, source],
            ),
            None => tx.execute(
                "DELETE FROM mdx_docs WHERE sheet = ?1 AND row = ?2 AND col = ?3",
                params![sheet, row.signed(), column],
            ),
        }
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    fn sql(value: &Value) -> Result<Sql, String> {
        Ok(match value {
            Value::Null => Sql::Null,
            Value::Bool(on) => Sql::Integer(i64::from(*on)),
            Value::Number(number) => match number.as_i64() {
                Some(whole) => Sql::Integer(whole),
                None => Sql::Real(number.as_f64().ok_or_else(|| "bad number".to_string())?),
            },
            Value::String(text) => Sql::Text(text.clone()),
            Value::Array(_) | Value::Object(_) => {
                return Err("a cell cannot hold an object".to_string())
            }
        })
    }
}

impl Store {
    /// Writes one cell of a column the sheet has.
    /// # Errors
    /// A workbook, sheet or row that is not there, or a database error.
    pub fn set_cell(
        &mut self,
        sheet: &str,
        row: u64,
        field_id: &str,
        value: &Value,
    ) -> Result<Cell, String> {
        let _ = table(sheet)?;
        let tx = self.change()?;
        let columns = Columns::read(&tx, sheet)?;
        let cell = Cell::write(&tx, sheet, row, columns.find(field_id)?, value)?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(cell)
    }

    /// Writes many cells in one step, all of them or none, and first makes
    /// the columns of `wanted` that are not there. Columns and rows that a
    /// write leaves empty go again. Answers the sheet's columns.
    /// # Errors
    /// A sheet or column that is not there, a refused value, or the database.
    pub fn set_cells(
        &mut self,
        sheet: &str,
        wanted: &[ColumnInput],
        cells: &[CellInput],
    ) -> Result<Value, String> {
        let _ = table(sheet)?;
        self.sheet_exists(sheet)?;
        if cells.len() > CellLimit::PerWrite as usize {
            return Err("at most 500 cells in one write".to_string());
        }
        let tx = self.change()?;
        let mut columns = Columns::read(&tx, sheet)?;
        columns.ensure(wanted)?;
        let (mut emptied, mut rows) = (Vec::new(), Vec::new());
        for cell in cells {
            let field = columns.find(cell.field())?;
            Cell::write(&tx, sheet, cell.row(), field, cell.value())?;
            if cell.value().is_null() {
                emptied.push(cell.field().clone());
                rows.push(cell.row());
            }
        }
        emptied.extend(wanted.iter().map(|column| column.id().clone()));
        emptied.sort();
        emptied.dedup();
        columns.sweep(&emptied, &rows)?;
        let fields = columns.into_fields();
        tx.commit().map_err(|e| e.to_string())?;
        Ok(json!({ "ok": true, "fields": fields }))
    }
}
