//! The bodies the sheets service takes.

use alloc::string::{String, ToString};
use serde::Deserialize;
use serde_json::Value;

/// A name for something new.
#[derive(Deserialize)]
pub struct Named {
    pub name: String,
}

/// A new field.
#[derive(Deserialize)]
pub struct FieldInput {
    pub name: String,
    pub kind: String,
}

/// One cell to write.
#[derive(Deserialize)]
pub struct CellInput {
    pub row: u64,
    pub field: String,
    pub value: Value,
}

/// A sheet's new name and what it keeps in view.
#[derive(Deserialize)]
pub struct SheetInput {
    pub name: Option<String>,
    #[serde(rename = "frozenRow")]
    pub frozen_row: Option<bool>,
    #[serde(rename = "frozenColumn")]
    pub frozen_column: Option<bool>,
}

/// A new name.
#[derive(Deserialize)]
pub struct RenameInput {
    pub name: String,
}

/// Style changes, checked where they are stored.
#[derive(Deserialize)]
pub struct StylesInput {
    pub changes: Value,
}

/// A row to insert or delete.
#[derive(Deserialize)]
pub struct RowShiftInput {
    pub row: u64,
    pub direction: String,
}

/// Cells to merge into one.
#[derive(Deserialize)]
pub struct MergeInput {
    pub row: u64,
    pub field: String,
    pub rowspan: u64,
    pub colspan: u64,
}

/// A merge to undo.
#[derive(Deserialize)]
pub struct UnmergeInput {
    pub row: u64,
    pub field: String,
}

/// MDX to render.
#[derive(Deserialize)]
pub struct MdxInput {
    pub source: String,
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
mod tests {
    use super::{RowShiftInput, SheetInput};
    use alloc::string::ToString;

    #[test]
    fn a_row_moves_one_of_two_ways() {
        let read = |direction: &str| RowShiftInput {
            row: 1,
            direction: direction.to_string(),
        };
        assert_eq!(read("insert").inserts(), Ok(true));
        assert_eq!(read("delete").inserts(), Ok(false));
        assert!(read("up").inserts().is_err());
    }

    #[test]
    fn a_sheet_may_change_one_thing() {
        let input: SheetInput = serde_json::from_str("{\"frozenRow\":true}").unwrap();
        assert_eq!(input.frozen_row, Some(true));
        assert!(input.name.is_none() && input.frozen_column.is_none());
    }
}
