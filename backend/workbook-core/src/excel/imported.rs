//! A sheet as an import reads it, whichever Excel format it came from.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde_json::Value;

/// A sheet's cells by row, then column.
pub type Grid = BTreeMap<usize, BTreeMap<usize, Value>>;

/// One sheet: its headers, and the rows and formulas below them.
#[derive(Default, losos_fields::Fields)]
#[fields(get, build)]
pub struct Imported {
    name: String,
    headers: Vec<String>,
    values: Vec<BTreeMap<usize, Value>>,
    /// Formula sources by row below the headers, then column.
    formulas: BTreeMap<(usize, usize), String>,
}

impl Imported {
    /// A sheet whose first row is the headers, a missing one named by its place.
    #[must_use]
    pub fn from_grid(name: String, grid: Grid) -> Self {
        let last = grid.values().filter_map(|row| row.keys().last().copied());
        let max_col = last.max().unwrap_or(0);
        let headers = (0..=max_col)
            .map(|col| {
                grid.get(&0)
                    .and_then(|r| r.get(&col))
                    .map(CellText::of)
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| format!("Column {}", col + 1))
            })
            .collect();
        let below = grid.into_iter().filter(|(row, _)| *row > 0);
        let values = below.map(|(_, cells)| cells).collect();
        Self {
            name,
            headers,
            values,
            formulas: BTreeMap::new(),
        }
    }
}

/// A cell's value as a header's text.
pub struct CellText;

impl CellText {
    #[must_use]
    pub fn of(value: &Value) -> String {
        match value {
            Value::String(text) => text.clone(),
            Value::Number(number) => number.to_string(),
            Value::Bool(truth) => truth.to_string(),
            _ => String::new(),
        }
    }
}
