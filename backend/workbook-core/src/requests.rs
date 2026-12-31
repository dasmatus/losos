//! The bodies the sheets service takes.

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde::Deserialize;
use serde_json::Value;

/// A name for something new.
#[derive(Deserialize, losos_fields::Fields)]
#[fields(get, take)]
pub struct Named {
    name: String,
}

/// A new field.
#[derive(Deserialize, losos_fields::Fields)]
#[fields(parts)]
pub struct FieldInput {
    name: String,
    kind: String,
}

/// One cell to write.
#[derive(Deserialize, losos_fields::Fields)]
#[fields(get, parts, new)]
pub struct CellInput {
    row: u64,
    field: String,
    value: Value,
}

/// A column the page shows and the sheet may not have yet: the id the page
/// gave it, and its place, 0 for A.
#[derive(Deserialize, losos_fields::Fields)]
#[fields(get, new)]
pub struct ColumnInput {
    id: String,
    position: usize,
}

/// Columns to make where the sheet has none.
#[derive(Deserialize, losos_fields::Fields)]
#[fields(get, take(columns))]
pub struct ColumnsInput {
    columns: Vec<ColumnInput>,
}

/// Cells to write in one step, and the columns some of them may need.
#[derive(Deserialize, losos_fields::Fields)]
#[fields(parts)]
pub struct CellsInput {
    #[serde(default)]
    columns: Vec<ColumnInput>,
    cells: Vec<CellInput>,
}

/// A sheet's new name and what it keeps in view.
#[derive(Deserialize, losos_fields::Fields)]
#[fields(parts)]
pub struct SheetInput {
    name: Option<String>,
    #[serde(rename = "frozenRow")]
    frozen_row: Option<bool>,
    #[serde(rename = "frozenColumn")]
    frozen_column: Option<bool>,
}

/// A new name.
#[derive(Deserialize, losos_fields::Fields)]
#[fields(get, take)]
pub struct RenameInput {
    name: String,
}

/// Style changes, checked where they are stored.
#[derive(Deserialize, losos_fields::Fields)]
#[fields(get, take)]
pub struct StylesInput {
    changes: Value,
}

/// A row to insert or delete.
#[derive(Deserialize, losos_fields::Fields)]
#[fields(get(row))]
pub struct RowShiftInput {
    row: u64,
    direction: String,
}

/// Cells to merge into one.
#[derive(Deserialize, losos_fields::Fields)]
#[fields(parts)]
pub struct MergeInput {
    row: u64,
    field: String,
    rowspan: u64,
    colspan: u64,
}

/// A merge to undo.
#[derive(Deserialize, losos_fields::Fields)]
#[fields(parts)]
pub struct UnmergeInput {
    row: u64,
    field: String,
}

/// MDX to render.
#[derive(Deserialize, losos_fields::Fields)]
#[fields(get, take)]
pub struct MdxInput {
    source: String,
}

impl RowShiftInput {
    /// Whether the row is inserted, or else deleted.
    /// # Errors
    /// When the direction is neither.
    pub fn inserts(&self) -> Result<bool, String> {
        match self.direction.as_str() {
            "insert" => Ok(true),
            "delete" => Ok(false),
            _ => Err("direction must be insert or delete".to_string()),
        }
    }
}

#[cfg(test)]
mod tests;
