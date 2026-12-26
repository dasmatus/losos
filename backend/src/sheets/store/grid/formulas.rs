//! A grid's formulas computed: every formula shares one table and is shown
//! only the rows it names, and one grid's work is bounded.

use super::super::{Field, FieldKind};
use super::reads::Reads;
use losos_sheets_core::Formula;
use serde_json::{json, Value};
use std::mem::take;

#[cfg(test)]
mod tests;

/// What computing one grid may take, for a box with two cores and 4 GiB.
pub(super) enum GridLimit {
    /// Rows read by all formulas together. A running total down a full grid
    /// of 10,000 rows reads 50 million.
    RowsRead = 64_000_000,
    /// Bytes of text all results hold together.
    ResultText = 64 * 1024 * 1024,
}

/// The sheet's rows as formulas name them, and the work still allowed.
pub(super) struct Formulas {
    rows: Vec<Value>,
    numbers: Vec<u64>,
    /// What reading the rows before each place costs, one entry longer.
    costs: Vec<u64>,
    reads_left: u64,
    text_left: usize,
}

impl Formulas {
    pub(super) fn new(rows: Vec<Value>) -> Self {
        Self::within(
            rows,
            GridLimit::RowsRead as u64,
            GridLimit::ResultText as usize,
        )
    }

    fn within(rows: Vec<Value>, reads_left: u64, text_left: usize) -> Self {
        let numbers = rows
            .iter()
            .map(|row| row.get("_row").and_then(Value::as_u64).unwrap_or(0))
            .collect();
        let mut costs = vec![0];
        let mut total = 0;
        for row in &rows {
            total += Self::cost(row);
            costs.push(total);
        }
        Self {
            rows,
            numbers,
            costs,
            reads_left,
            text_left,
        }
    }

    /// A row costs one read, and more when it is very wide or holds long text.
    fn cost(row: &Value) -> u64 {
        let Some(cells) = row.as_object() else {
            return 1;
        };
        let text: usize = cells.values().filter_map(Value::as_str).map(str::len).sum();
        1 + cells.len() as u64 / 32 + text as u64 / 1024
    }

    /// Computes every formula of the grid, with the same engine the page's
    /// WASM uses, so a cross-row reference sees the committed table.
    pub(super) fn fill(mut self, fields: &[Field], out: &mut [Value]) {
        let formulas: Vec<&Field> = fields
            .iter()
            .filter(|field| field.kind == FieldKind::Formula)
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
        let reads = Reads::of(&formula);
        let runs = reads.places(&self.numbers);
        let seen: u64 = runs
            .iter()
            .map(|&(start, end)| self.costs[end] - self.costs[start])
            .sum();
        let times = reads.others.len() as u64;
        let own_cost = self.costs[place + 1] - self.costs[place];
        self.reads_left = self
            .reads_left
            .checked_sub(1 + reads.own * own_cost + times.saturating_mul(seen))
            .ok_or_else(|| "this sheet's formulas read too many cells".to_string())?;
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
        self.text_left = self
            .text_left
            .checked_sub(value.as_str().map_or(0, str::len))
            .ok_or_else(|| "this sheet's formulas make too much text".to_string())?;
        Ok(value)
    }
}
