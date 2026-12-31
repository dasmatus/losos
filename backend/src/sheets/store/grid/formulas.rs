//! A grid's formulas computed: every formula shares one table and is shown
//! only the rows it names, and one grid's work is bounded.

use super::super::{Field, FieldKind};
use super::reads::Reads;
use losos_sheets_core::Formula;
use losos_workbook_core::grid::work::GridWork;
use serde_json::{json, Value};
use std::mem::take;

#[cfg(test)]
mod tests;

/// The sheet's rows as formulas name them, and the work still allowed.
pub(super) struct Formulas {
    rows: Vec<Value>,
    work: GridWork,
}

impl Formulas {
    pub(super) fn new(rows: Vec<Value>) -> Self {
        let work = GridWork::new(&rows);
        Self { rows, work }
    }

    /// Computes every formula of the grid, with the same engine the page's
    /// WASM uses, so a cross-row reference sees the committed table.
    pub(super) fn fill(mut self, fields: &[Field], out: &mut [Value]) {
        let formulas: Vec<&Field> = fields
            .iter()
            .filter(|field| matches!(field.kind, FieldKind::Formula | FieldKind::Any))
            .collect();
        for (place, row) in out.iter_mut().enumerate() {
            let Some(cells) = row.get_mut("cells").and_then(Value::as_object_mut) else {
                continue;
            };
            let mut own = None;
            for field in &formulas {
                let Some(Value::Object(cell)) = cells.get_mut(&field.column) else {
                    continue;
                };
                let Some(source) = cell.get("raw").and_then(Value::as_str) else {
                    continue;
                };
                if field.kind == FieldKind::Any && !source.starts_with('=') {
                    continue;
                }
                let own = own.get_or_insert_with(|| self.rows[place].clone());
                match self.evaluate(source, own, place) {
                    Ok(value) => cell.insert("value".to_string(), value),
                    Err(reason) => cell.insert("error".to_string(), json!(reason)),
                };
            }
        }
    }

    /// One formula's value for the row at `place`, a copy of which is `own`.
    fn evaluate(&mut self, source: &str, own: &Value, place: usize) -> Result<Value, String> {
        let formula = Formula::parse(source)?;
        let runs = self.work.read(&Reads::of(&formula), place)?;
        // The rows are moved out and back, never copied.
        let mut table = Vec::new();
        for &(start, end) in &runs {
            table.extend(self.rows[start..end].iter_mut().map(take));
        }
        let mut table = Value::Array(table);
        let value = formula.evaluate(own, &table);
        let mut back = table.as_array_mut().map(take).into_iter().flatten();
        for (start, end) in runs {
            for (row, read) in self.rows[start..end].iter_mut().zip(back.by_ref()) {
                *row = read;
            }
        }
        let value = value?;
        self.work.made(&value)?;
        Ok(value)
    }
}
