//! A sheet's columns: read, added, removed, and made by a write to one that
//! so far only the page showed.

use super::{clean_name, field_letter, id_ok, safe_id, table, Field, FieldKind, Store};
use crate::cloud::convert::Signed;
use losos_db::{params, Transaction};
use losos_workbook_core::requests::ColumnInput;
use serde_json::{json, Value};
use std::collections::BTreeMap;

mod listed;
mod removed;

/// How wide a sheet may be.
pub(super) enum ColumnLimit {
    PerSheet = 256,
}

/// The columns of one sheet while a transaction changes them.
pub(super) struct Columns<'store> {
    tx: &'store Transaction<'store>,
    sheet: &'store str,
    fields: Vec<Field>,
    /// What an id the page gave stands for, where someone else was first.
    renamed: BTreeMap<String, String>,
}

impl<'store> Columns<'store> {
    pub(super) fn read(
        tx: &'store Transaction<'store>,
        sheet: &'store str,
    ) -> Result<Self, String> {
        Ok(Self {
            fields: Field::of_sheet(tx, sheet)?,
            renamed: BTreeMap::new(),
            tx,
            sheet,
        })
    }

    pub(super) fn into_fields(self) -> Vec<Field> {
        self.fields
    }

    /// The column an id stands for.
    pub(super) fn find(&self, id: &str) -> Result<&Field, String> {
        let id = self.renamed.get(id).map_or(id, String::as_str);
        self.fields
            .iter()
            .find(|field| field.id == id)
            .ok_or_else(|| "no such field".to_string())
    }

    /// Makes every column that is not there. Two people may write to the
    /// same empty column at once: the second id then stands for the first.
    pub(super) fn ensure(&mut self, wanted: &[ColumnInput]) -> Result<(), String> {
        for column in wanted {
            id_ok(column.id())?;
            if self.fields.iter().any(|field| field.id == *column.id()) {
                continue;
            }
            let there = self
                .fields
                .iter()
                .find(|field| field.position == column.position());
            if let Some(field) = there {
                self.renamed.insert(column.id().clone(), field.id.clone());
                continue;
            }
            let name = field_letter(column.position());
            self.add(column.id(), &name, FieldKind::Any, column.position())?;
        }
        Ok(())
    }

    fn add(
        &mut self,
        id: &str,
        name: &str,
        kind: FieldKind,
        position: usize,
    ) -> Result<Field, String> {
        if position >= ColumnLimit::PerSheet as usize {
            return Err("a sheet may have at most 256 fields".to_string());
        }
        let taken: i64 = self
            .tx
            .query_row(
                "SELECT count(*) FROM fields WHERE id = ?1",
                params![id],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())?;
        if taken > 0 {
            return Err("that column belongs to another sheet".to_string());
        }
        let number = |field: &Field| field.column.strip_prefix('c')?.parse::<usize>().ok();
        let next = self
            .fields
            .iter()
            .filter_map(number)
            .max()
            .map_or(0, |last| last + 1);
        let field = Field {
            id: id.to_string(),
            sheet: self.sheet.to_string(),
            name: name.to_string(),
            kind,
            position,
            column: format!("c{next}"),
        };
        self.tx
            .execute(
                &format!(
                    "ALTER TABLE \"{}\" ADD COLUMN \"{}\" {}",
                    table(self.sheet)?,
                    field.column,
                    kind.sql_type()
                ),
                [],
            )
            .map_err(|e| e.to_string())?;
        self.tx
            .execute(
                "INSERT INTO fields (id, sheet, name, kind, position, col) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![id, self.sheet, name, kind.as_str(), position.signed(), field.column],
            )
            .map_err(|e| e.to_string())?;
        self.fields.push(field.clone());
        self.fields.sort_by_key(|field| field.position);
        Ok(field)
    }

    /// The first place from the left with no column.
    fn free(&self) -> usize {
        let taken = |place: &usize| self.fields.iter().any(|field| field.position == *place);
        (0..self.fields.len())
            .find(|place| !taken(place))
            .unwrap_or(self.fields.len())
    }
}

impl Store {
    /// # Errors
    /// A workbook, sheet or row that is not there, or a database error.
    pub fn fields(&self, sheet: &str) -> Result<Vec<Field>, String> {
        let _ = table(sheet)?;
        Field::of_sheet(&self.conn, sheet)
    }

    /// Adds a typed column in the first empty place. `kind` is one of text,
    /// number, boolean, date, formula, mdx or any.
    /// # Errors
    /// A workbook, sheet or row that is not there, or a database error.
    pub fn add_field(&mut self, sheet: &str, name: &str, kind: FieldKind) -> Result<Field, String> {
        let _ = table(sheet)?;
        self.sheet_exists(sheet)?;
        let name = clean_name(name, "Column");
        let tx = self.change()?;
        let mut columns = Columns::read(&tx, sheet)?;
        let place = columns.free();
        let field = columns.add(&safe_id(), &name, kind, place)?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(field)
    }

    /// Makes the columns the page showed and the sheet did not have, for a
    /// style, a merge or a name in one. Answers the sheet's columns.
    /// # Errors
    /// A place past the last column, or a database error.
    pub fn ensure_columns(&mut self, sheet: &str, wanted: &[ColumnInput]) -> Result<Value, String> {
        let _ = table(sheet)?;
        self.sheet_exists(sheet)?;
        let tx = self.change()?;
        let mut columns = Columns::read(&tx, sheet)?;
        columns.ensure(wanted)?;
        let fields = columns.into_fields();
        tx.commit().map_err(|e| e.to_string())?;
        Ok(json!({ "ok": true, "fields": fields }))
    }
}
