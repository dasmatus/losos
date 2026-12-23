//! BIFF8, the records inside an `.xls`: shared strings, sheets and cells.

use super::budget::Budget;
use super::{
    biff_string, cell_text, records, rk, u16le, u32le, u64le, Imported, MAX_COLS, MAX_ROWS,
    MAX_SHEETS,
};
use serde_json::Value;
use std::collections::BTreeMap;

/// A sheet's cells by row, then column.
type Grid = BTreeMap<usize, BTreeMap<usize, Value>>;

/// The workbook being read: sheet names, shared strings and the grids.
pub(super) struct Biff<'a> {
    names: Vec<String>,
    shared: Vec<Value>,
    grids: Vec<Grid>,
    current: usize,
    budget: &'a mut Budget,
}

impl<'a> Biff<'a> {
    /// Two passes: the shared-string table can appear after a cell record in a
    /// file written by some tools, so it is collected before values are read.
    pub(super) fn parse(stream: &[u8], budget: &'a mut Budget) -> Result<Vec<Imported>, String> {
        let records = records(stream)?;
        let (names, sst_raw) = Self::names_and_strings(&records)?;
        let mut biff = Biff {
            names,
            shared: Self::shared(&sst_raw)?,
            grids: Vec::new(),
            current: 0,
            budget,
        };
        for (id, data) in &records {
            biff.record(*id, data)?;
        }
        Ok(biff.sheets())
    }

    /// The sheet names and the raw shared-string table, continuations joined.
    fn names_and_strings(records: &[(u16, &[u8])]) -> Result<(Vec<String>, Vec<u8>), String> {
        let mut names = Vec::new();
        let mut sst_raw: Vec<u8> = Vec::new();
        let mut in_sst = false;
        for (id, data) in records {
            match *id {
                0x003C if in_sst => sst_raw.extend_from_slice(data),
                0x00FC => {
                    in_sst = true;
                    sst_raw.clear();
                    sst_raw.extend_from_slice(data);
                }
                0x0085 => {
                    let (name, _) = biff_string(data, 8)?;
                    names.push(name);
                }
                _ => in_sst = false,
            }
        }
        Ok((names, sst_raw))
    }

    /// The shared strings, out of their table.
    fn shared(sst_raw: &[u8]) -> Result<Vec<Value>, String> {
        let mut shared = Vec::new();
        if !sst_raw.is_empty() {
            let total = u32le(sst_raw, 0)? as usize;
            let mut at = 4usize;
            for _ in 0..total.min(MAX_ROWS) {
                let (text, used) = biff_string(sst_raw, at)?;
                if used == 0 {
                    break;
                }
                shared.push(Value::String(text));
                at += used;
            }
        }
        Ok(shared)
    }

    /// One record: a new sheet, or a cell of the current one.
    fn record(&mut self, id: u16, data: &[u8]) -> Result<(), String> {
        if id == 0x0809 && u16le(data, 2)? == 0x0010 {
            self.current = self.grids.len();
            self.grids.push(Grid::new());
            return Ok(());
        }
        match id {
            0x00FD => {
                let (row, col) = (u16le(data, 0)? as usize, u16le(data, 2)? as usize);
                let text = self.shared.get(u32le(data, 6)? as usize);
                let value = text.map_or(Ok(Value::Null), |text| self.budget.copy_value(text))?;
                self.put(row, col, value)?;
            }
            0x0203 => {
                let (row, col) = (u16le(data, 0)? as usize, u16le(data, 2)? as usize);
                self.put(row, col, Value::from(f64::from_bits(u64le(data, 6)?)))?;
            }
            0x027E => {
                let (row, col) = (u16le(data, 0)? as usize, u16le(data, 2)? as usize);
                self.put(row, col, rk(u32le(data, 6)?))?;
            }
            0x00BD => {
                let row = u16le(data, 0)? as usize;
                let first = u16le(data, 2)? as usize;
                let last = u16le(data, 4)? as usize;
                for col in first..=last.min(first + MAX_COLS - 1) {
                    if let Ok(v) = u32le(data, 6 + (col - first) * 6 + 2) {
                        self.put(row, col, rk(v))?;
                    }
                }
            }
            0x0204 => {
                let (row, col) = (u16le(data, 0)? as usize, u16le(data, 2)? as usize);
                let (text, _) = biff_string(data, 6)?;
                let value = Value::String(self.budget.copy(&text)?);
                self.put(row, col, value)?;
            }
            0x0205 => {
                let (row, col) = (u16le(data, 0)? as usize, u16le(data, 2)? as usize);
                let (byte, kind) = (
                    data.get(6).copied().unwrap_or(0),
                    data.get(7).copied().unwrap_or(0),
                );
                let value = if kind == 0 {
                    Value::Bool(byte != 0)
                } else {
                    Value::String(format!("Excel error {byte}"))
                };
                self.put(row, col, value)?;
            }
            0x0006 => {
                let (row, col) = (u16le(data, 0)? as usize, u16le(data, 2)? as usize);
                let bits = u64le(data, 6)?;
                let cached = if bits & 0xFFFF_0000_0000_0000 == 0xFFFF_0000_0000_0000 {
                    Value::Null
                } else {
                    Value::from(f64::from_bits(bits))
                };
                self.put(row, col, cached)?;
                // parse_xls notes, once per sheet, that formulas are cached values.
            }
            _ => {}
        }
        Ok(())
    }

    fn put(&mut self, row: usize, col: usize, value: Value) -> Result<(), String> {
        if self.current >= self.grids.len() || row >= MAX_ROWS || col >= MAX_COLS {
            return Ok(());
        }
        self.budget.cell()?;
        self.grids[self.current]
            .entry(row)
            .or_default()
            .insert(col, value);
        Ok(())
    }

    /// Each grid as a sheet: its first row the headers.
    fn sheets(self) -> Vec<Imported> {
        let Biff {
            names, mut grids, ..
        } = self;
        grids.truncate(MAX_SHEETS);
        let mut out = Vec::new();
        for (index, grid) in grids.into_iter().enumerate() {
            let name = names
                .get(index)
                .cloned()
                .unwrap_or_else(|| format!("Sheet {}", index + 1));
            let last = grid.values().filter_map(|row| row.keys().last().copied());
            let max_col = last.max().unwrap_or(0);
            let headers = (0..=max_col)
                .map(|col| {
                    grid.get(&0)
                        .and_then(|r| r.get(&col))
                        .map(cell_text)
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| format!("Column {}", col + 1))
                })
                .collect();
            let below = grid.into_iter().filter(|(row, _)| *row > 0);
            let values = below.map(|(_, cells)| cells).collect();
            out.push(Imported {
                name,
                headers,
                values,
                formulas: BTreeMap::new(),
            });
        }
        out
    }
}
