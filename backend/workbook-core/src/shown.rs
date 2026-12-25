//! A field as a file shows it, and its value in a row of the grid.

use serde_json::Value;

/// The parts of a sheet's field that CSV and the exports need.
#[derive(Clone, Copy, losos_fields::Fields)]
#[fields(get(name, number), build)]
pub struct ShownField<'a> {
    /// The name its owner gave it.
    name: &'a str,
    /// The column the grid's rows keep it under.
    column: &'a str,
    /// Whether the field holds numbers.
    number: bool,
}

impl ShownField<'_> {
    /// The field's computed value in a row of the grid, or its source where
    /// there is none.
    #[must_use]
    pub fn value<'row>(&self, row: &'row Value) -> Option<&'row Value> {
        row.get("cells")
            .and_then(|cells| cells.get(self.column))
            .and_then(|cell| cell.get("value").or_else(|| cell.get("raw")))
    }
}
