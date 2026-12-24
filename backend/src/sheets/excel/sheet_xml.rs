//! One worksheet's XML: its cells, their values and formulas.

use super::budget::Budget;
use super::notes::Notes;
use super::{
    attrs, cell_text, local, reference, resolve_ref, text_of, Imported, MAX_COLS, MAX_ROWS,
};
use quick_xml::events::{BytesStart, Event};
use quick_xml::reader::Reader;
use serde_json::Value;
use std::collections::BTreeMap;
use std::io::Cursor;

/// The cells read so far, and the cell being read.
#[derive(Default)]
pub(super) struct SheetXml {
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

impl SheetXml {
    pub(super) fn parse(
        name: &str,
        xml: &[u8],
        shared: &[String],
        budget: &mut Budget,
        notes: &mut Notes,
    ) -> Result<Imported, String> {
        let mut reader = Reader::from_reader(Cursor::new(xml));
        let mut buf = Vec::new();
        let mut sheet = SheetXml {
            row: 1,
            ..SheetXml::default()
        };
        loop {
            match reader
                .read_event_into(&mut buf)
                .map_err(|e| e.to_string())?
            {
                Event::Start(e) => sheet.start(&e, name)?,
                Event::Text(e) if !sheet.capture.is_empty() => sheet.text(&text_of(&e)),
                Event::GeneralRef(r) if !sheet.capture.is_empty() => {
                    if let Some(value) = resolve_ref(r.as_ref()) {
                        sheet.text(&value);
                    }
                }
                Event::End(e) => sheet.end(&local(e.name().as_ref()), name, shared, budget)?,
                Event::Eof => break,
                _ => {}
            }
            buf.clear();
        }
        Ok(sheet.finish(name, notes))
    }

    fn start(&mut self, start: &BytesStart<'_>, name: &str) -> Result<(), String> {
        let tag = local(start.name().as_ref());
        match tag.as_str() {
            "row" => {
                self.row = attrs(start)
                    .get("r")
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(self.rows.len() + 1);
            }
            "c" => {
                let a = attrs(start);
                let ref_name = a.get("r").cloned().unwrap_or_default();
                (self.cell_col, self.cell_row) = if ref_name.is_empty() {
                    (0, self.row)
                } else {
                    reference(&ref_name).map_err(|e| format!("{name}: {e}"))?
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

    fn text(&mut self, value: &str) {
        match self.capture.as_str() {
            "f" => self.cell_formula.push_str(value),
            "v" | "t" => self.cell_value.push_str(value),
            _ => {}
        }
    }

    fn end(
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
                if self.cell_col >= MAX_COLS || self.cell_row == 0 || self.cell_row > MAX_ROWS {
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
    fn finish(self, name: &str, notes: &mut Notes) -> Imported {
        let SheetXml {
            mut rows, formulas, ..
        } = self;
        if rows.is_empty() {
            notes.sheet(name, "empty sheet");
        }
        let headers = rows.first().map_or_default(|first| {
            (0..MAX_COLS)
                .filter_map(|i| first.get(&i).map(cell_text))
                .collect::<Vec<_>>()
        });
        let headers = if headers.is_empty() {
            (0..rows.first().map_or(0, std::collections::BTreeMap::len))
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
        Imported {
            name: name.to_string(),
            headers,
            values,
            formulas,
        }
    }
}
