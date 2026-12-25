//! One worksheet's cells, their values and formulas, from its XML's events.

use super::budget::Budget;
use super::column::Column;
use super::imported::{CellText, Imported};
use super::limits::ExcelLimit;
use super::notes::Notes;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde_json::Value;

/// The cells read so far, and the cell being read.
pub struct SheetCells {
    in_cell: bool,
    capture: String,
    cell_col: usize,
    cell_row: usize,
    cell_type: String,
    cell_value: String,
    cell_formula: String,
    row: usize,
    rows: Vec<BTreeMap<usize, Value>>,
    formulas: BTreeMap<(usize, usize), String>,
}

impl SheetCells {
    /// A sheet nothing was read of yet.
    #[must_use]
    pub fn new() -> Self {
        Self {
            in_cell: false,
            capture: String::new(),
            cell_col: 0,
            cell_row: 0,
            cell_type: String::new(),
            cell_value: String::new(),
            cell_formula: String::new(),
            row: 1,
            rows: Vec::new(),
            formulas: BTreeMap::new(),
        }
    }

    /// Whether text here belongs to a cell's value or formula.
    #[must_use]
    pub fn capturing(&self) -> bool {
        !self.capture.is_empty()
    }

    /// An element's start: its local name and its attributes, if asked for.
    /// # Errors
    /// When a cell's reference cannot be read.
    pub fn start(
        &mut self,
        tag: String,
        attributes: impl FnOnce() -> BTreeMap<String, String>,
        name: &str,
    ) -> Result<(), String> {
        match tag.as_str() {
            "row" => {
                self.row = attributes()
                    .get("r")
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(self.rows.len() + 1);
            }
            "c" => {
                let a = attributes();
                let ref_name = a.get("r").cloned().unwrap_or_default();
                (self.cell_col, self.cell_row) = if ref_name.is_empty() {
                    (0, self.row)
                } else {
                    Column::reference(&ref_name).map_err(|e| format!("{name}: {e}"))?
                };
                self.cell_type = a.get("t").cloned().unwrap_or_default();
                self.cell_value.clear();
                self.cell_formula.clear();
                self.in_cell = true;
            }
            "v" | "t" | "f" if self.in_cell => self.capture = tag,
            _ => {}
        }
        Ok(())
    }

    /// Text or a resolved entity inside a cell.
    pub fn text(&mut self, value: &str) {
        match self.capture.as_str() {
            "f" => self.cell_formula.push_str(value),
            "v" | "t" => self.cell_value.push_str(value),
            _ => {}
        }
    }

    /// An element's end, which closes a cell.
    /// # Errors
    /// When the cell is off the grid or past the budget.
    pub fn end(
        &mut self,
        tag: &str,
        name: &str,
        shared: &[String],
        budget: &mut Budget,
    ) -> Result<(), String> {
        match tag {
            "v" | "t" | "f" => self.capture.clear(),
            "c" if self.in_cell => {
                self.in_cell = false;
                if self.cell_col >= ExcelLimit::Cols.count()
                    || self.cell_row == 0
                    || self.cell_row > ExcelLimit::Rows.count()
                {
                    return Err(format!("{name}: cell outside the supported grid"));
                }
                let index = self.cell_row - 1;
                while self.rows.len() <= index {
                    self.rows.push(BTreeMap::new());
                }
                budget.cell()?;
                let value = self.value(shared, budget)?;
                self.rows[index].insert(self.cell_col, value);
                if !self.cell_formula.is_empty() {
                    let formula = budget.copy(self.cell_formula.trim())?;
                    self.formulas.insert((index, self.cell_col), formula);
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// The cell's value, by its type.
    fn value(&self, shared: &[String], budget: &mut Budget) -> Result<Value, String> {
        let raw = &self.cell_value;
        Ok(match self.cell_type.as_str() {
            "s" => match shared.get(raw.parse::<usize>().unwrap_or(usize::MAX)) {
                Some(text) => Value::String(budget.copy(text)?),
                None => Value::Null,
            },
            "b" => Value::Bool(raw == "1" || raw.eq_ignore_ascii_case("true")),
            "str" | "e" | "d" | "inlineStr" => Value::String(budget.copy(raw)?),
            _ => match raw.parse::<f64>() {
                Ok(number) => Value::from(number),
                Err(_) => Value::String(budget.copy(raw)?),
            },
        })
    }

    /// The sheet as imported: its first row the headers, the rest values.
    #[must_use]
    pub fn finish(self, name: &str, notes: &mut Notes) -> Imported {
        let SheetCells {
            mut rows, formulas, ..
        } = self;
        if rows.is_empty() {
            notes.sheet(name, "empty sheet");
        }
        let headers = rows.first().map_or_default(|first| {
            (0..ExcelLimit::Cols.count())
                .filter_map(|i| first.get(&i).map(CellText::of))
                .collect::<Vec<_>>()
        });
        let headers = if headers.is_empty() {
            (0..rows.first().map_or(0, BTreeMap::len))
                .map(|i| format!("Column {}", i + 1))
                .collect()
        } else {
            headers
        };
        let values = if rows.is_empty() {
            Vec::new()
        } else {
            rows.split_off(1)
        };
        // Header names are dropped from the formula map, which is indexed from
        // the first data row.
        let formulas = formulas
            .into_iter()
            .filter(|((row, _), _)| *row > 0)
            .map(|((row, col), f)| ((row - 1, col), f))
            .collect();
        Imported::build()
            .name(name.to_string())
            .headers(headers)
            .values(values)
            .formulas(formulas)
            .done()
    }
}

impl Default for SheetCells {
    fn default() -> Self {
        Self::new()
    }
}
