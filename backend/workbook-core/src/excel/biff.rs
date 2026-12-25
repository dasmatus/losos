//! BIFF8, the records inside an `.xls`: shared strings, sheets and cells.

use super::budget::Budget;
use super::bytes::Le;
use super::imported::{Grid, Imported};
use super::limits::ExcelLimit;
use super::record::{BiffText, Record, Rk};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use serde_json::Value;

/// The workbook being read: sheet names, shared strings and the grids.
pub struct Biff<'a> {
    names: Vec<String>,
    shared: Vec<Value>,
    grids: Vec<Grid>,
    current: usize,
    budget: &'a mut Budget,
}

impl<'a> Biff<'a> {
    /// Two passes: the shared-string table can appear after a cell record in a
    /// file written by some tools, so it is collected before values are read.
    /// # Errors
    /// When a record is damaged, or the sheets hold more than `budget`.
    pub fn parse(stream: &[u8], budget: &'a mut Budget) -> Result<Vec<Imported>, String> {
        let records = Record::all(stream)?;
        let (names, sst_raw) = Self::names_and_strings(&records)?;
        let mut biff = Biff {
            names,
            shared: Self::shared(&sst_raw)?,
            grids: Vec::new(),
            current: 0,
            budget,
        };
        for Record { id, data } in &records {
            biff.record(*id, data)?;
        }
        Ok(biff.sheets())
    }

    /// The sheet names and the raw shared-string table, continuations joined.
    fn names_and_strings(records: &[Record<'_>]) -> Result<(Vec<String>, Vec<u8>), String> {
        let mut names = Vec::new();
        let mut sst_raw: Vec<u8> = Vec::new();
        let mut in_sst = false;
        for Record { id, data } in records {
            match *id {
                0x003C if in_sst => sst_raw.extend_from_slice(data),
                0x00FC => {
                    in_sst = true;
                    sst_raw.clear();
                    sst_raw.extend_from_slice(data);
                }
                0x0085 => {
                    let (name, _) = BiffText::read(data, 8)?;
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
            let total = Le(sst_raw).u32(0)? as usize;
            let mut at = 4usize;
            for _ in 0..total.min(ExcelLimit::Rows.count()) {
                let (text, used) = BiffText::read(sst_raw, at)?;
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
        if id == 0x0809 && Le(data).u16(2)? == 0x0010 {
            self.current = self.grids.len();
            self.grids.push(Grid::new());
            return Ok(());
        }
        match id {
            0x00FD => {
                let (row, col) = (Le(data).u16(0)? as usize, Le(data).u16(2)? as usize);
                let text = self.shared.get(Le(data).u32(6)? as usize);
                let value = text.map_or(Ok(Value::Null), |text| self.budget.copy_value(text))?;
                self.put(row, col, value)?;
            }
            0x0203 => {
                let (row, col) = (Le(data).u16(0)? as usize, Le(data).u16(2)? as usize);
                self.put(row, col, Value::from(f64::from_bits(Le(data).u64(6)?)))?;
            }
            0x027E => {
                let (row, col) = (Le(data).u16(0)? as usize, Le(data).u16(2)? as usize);
                self.put(row, col, Rk::value(Le(data).u32(6)?))?;
            }
            0x00BD => {
                let row = Le(data).u16(0)? as usize;
                let first = Le(data).u16(2)? as usize;
                let last = Le(data).u16(4)? as usize;
                for col in first..=last.min(first + ExcelLimit::Cols.count() - 1) {
                    if let Ok(v) = Le(data).u32(6 + (col - first) * 6 + 2) {
                        self.put(row, col, Rk::value(v))?;
                    }
                }
            }
            0x0204 => {
                let (row, col) = (Le(data).u16(0)? as usize, Le(data).u16(2)? as usize);
                let (text, _) = BiffText::read(data, 6)?;
                let value = Value::String(self.budget.copy(&text)?);
                self.put(row, col, value)?;
            }
            0x0205 => {
                let (row, col) = (Le(data).u16(0)? as usize, Le(data).u16(2)? as usize);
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
                let (row, col) = (Le(data).u16(0)? as usize, Le(data).u16(2)? as usize);
                let bits = Le(data).u64(6)?;
                let cached = if bits & 0xFFFF_0000_0000_0000 == 0xFFFF_0000_0000_0000 {
                    Value::Null
                } else {
                    Value::from(f64::from_bits(bits))
                };
                self.put(row, col, cached)?;
                // The import notes, once per sheet, that formulas are cached values.
            }
            _ => {}
        }
        Ok(())
    }

    fn put(&mut self, row: usize, col: usize, value: Value) -> Result<(), String> {
        if self.current >= self.grids.len()
            || row >= ExcelLimit::Rows.count()
            || col >= ExcelLimit::Cols.count()
        {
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
        grids.truncate(ExcelLimit::Sheets.count());
        let mut out = Vec::new();
        for (index, grid) in grids.into_iter().enumerate() {
            let name = names
                .get(index)
                .cloned()
                .unwrap_or_else(|| format!("Sheet {}", index + 1));
            out.push(Imported::from_grid(name, grid));
        }
        out
    }
}

#[cfg(test)]
mod tests;
