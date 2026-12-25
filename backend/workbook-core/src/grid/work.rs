//! The work one grid's formulas may take together.

use super::refs::RowRefs;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use serde_json::Value;

/// What computing one grid may take, for a box with two cores and 4 GiB.
enum GridLimit {
    /// Rows read by all formulas together. A running total down a full grid
    /// of 10,000 rows reads 50 million.
    RowsRead = 64_000_000,
    /// Bytes of text all results hold together.
    ResultText = 64 * 1024 * 1024,
}

/// What reading each row costs, and the work still allowed.
pub struct GridWork {
    numbers: Vec<u64>,
    /// What reading the rows before each place costs, one entry longer.
    costs: Vec<u64>,
    reads_left: u64,
    text_left: usize,
}

impl GridWork {
    /// The work a grid of `rows` may take, each row as formulas name it.
    #[must_use]
    pub fn new(rows: &[Value]) -> Self {
        Self::within(
            rows,
            GridLimit::RowsRead as u64,
            GridLimit::ResultText as usize,
        )
    }

    /// The same with other bounds.
    #[must_use]
    pub fn within(rows: &[Value], reads_left: u64, text_left: usize) -> Self {
        let numbers = rows
            .iter()
            .map(|row| row.get("_row").and_then(Value::as_u64).unwrap_or(0))
            .collect();
        let mut costs = vec![0];
        let mut total = 0;
        for row in rows {
            total += Self::cost(row);
            costs.push(total);
        }
        Self {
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

    /// Charges what the formula in the row at `place` reads, and says where
    /// the rows it names are.
    /// # Errors
    /// When the grid's formulas have read too much.
    pub fn read(&mut self, refs: &RowRefs, place: usize) -> Result<Vec<(usize, usize)>, String> {
        let runs = refs.places(&self.numbers);
        let seen: u64 = runs
            .iter()
            .map(|&(start, end)| self.costs[end] - self.costs[start])
            .sum();
        let times = refs.others.len() as u64;
        let own_cost = self.costs[place + 1] - self.costs[place];
        self.reads_left = self
            .reads_left
            .checked_sub(1 + refs.own * own_cost + times.saturating_mul(seen))
            .ok_or_else(|| "this sheet's formulas read too many cells".to_string())?;
        Ok(runs)
    }

    /// Charges the text a formula made.
    /// # Errors
    /// When the grid's results hold too much.
    pub fn made(&mut self, value: &Value) -> Result<(), String> {
        self.text_left = self
            .text_left
            .checked_sub(value.as_str().map_or(0, str::len))
            .ok_or_else(|| "this sheet's formulas make too much text".to_string())?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{GridWork, RowRefs};
    use serde_json::json;

    #[test]
    fn reads_and_text_are_charged() {
        let long = "x".repeat(2048);
        let rows = [json!({ "_row": 1 }), json!({ "_row": 2, "A": long })];
        let refs = RowRefs {
            own: 1,
            others: [(2, 2)].into(),
        };
        // One for the formula, one for its own row, three for the long one.
        let mut work = GridWork::within(&rows, 5, 4);
        assert_eq!(work.read(&refs, 0).unwrap(), [(1, 2)]);
        assert!(work.read(&refs, 0).unwrap_err().contains("too many"));
        work.made(&json!("text")).unwrap();
        assert!(work.made(&json!("t")).unwrap_err().contains("too much"));
    }
}
