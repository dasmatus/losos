//! A workbook's sheets as an export writes them: plain cells under a header
//! row, each sheet under a name both formats take.

use crate::shown::ShownField;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde_json::Value;

/// The bounds of one export.
enum ExportLimit {
    /// Cells in all sheets together.
    Cells = 2_000_000,
    /// Characters of a sheet's name, as many as Excel takes.
    SheetName = 31,
}

/// One cell's value.
#[derive(Clone, Debug, PartialEq)]
pub enum Val {
    Empty,
    Text(String),
    Num(f64),
    Bool(bool),
}

impl Val {
    /// A stored value; text in a `number` column is a number if it reads as
    /// one, and a number no file can hold is left out.
    #[must_use]
    pub fn of(cell: Option<&Value>, number: bool) -> Self {
        let Some(value) = cell else {
            return Self::Empty;
        };
        let val = match value {
            Value::String(s) => {
                if number {
                    if let Ok(n) = s.parse::<f64>() {
                        Self::Num(n)
                    } else {
                        Self::Text(s.clone())
                    }
                } else {
                    Self::Text(s.clone())
                }
            }
            Value::Number(n) => match n.as_f64() {
                Some(f) => Self::Num(f),
                None => Self::Empty,
            },
            Value::Bool(b) => Self::Bool(*b),
            _ => Self::Empty,
        };
        match val {
            Self::Num(n) if !n.is_finite() => Self::Empty,
            other => other,
        }
    }
}

/// One sheet; its first row holds the field names.
#[derive(losos_fields::Fields)]
#[fields(get, new)]
pub struct Table {
    name: String,
    rows: Vec<Vec<Val>>,
}

/// The sheets of one export so far.
#[derive(Default)]
pub struct Tables {
    all: Vec<Table>,
    cells: usize,
}

impl Tables {
    /// Adds a sheet from its fields and the rows of its grid.
    pub fn add(&mut self, name: &str, fields: &[ShownField<'_>], rows: &[Value]) {
        let mut cells = Vec::with_capacity(rows.len() + 1);
        cells.push(
            fields
                .iter()
                .map(|field| Val::Text(field.name().to_string()))
                .collect::<Vec<_>>(),
        );
        for row in rows {
            cells.push(
                fields
                    .iter()
                    .map(|field| Val::of(field.value(row), field.number()))
                    .collect(),
            );
        }
        self.cells += cells.iter().map(Vec::len).sum::<usize>();
        let name = self.name(name);
        self.all.push(Table { name, rows: cells });
    }

    /// The sheets to write.
    /// # Errors
    /// When they hold too many cells together.
    pub fn finish(self) -> Result<Vec<Table>, String> {
        if self.cells > ExportLimit::Cells as usize {
            return Err("workbook is too large to export".to_string());
        }
        Ok(self.all)
    }

    /// The name with what Excel refuses replaced, cut to length and numbered
    /// when another sheet has it.
    fn name(&self, raw: &str) -> String {
        let replaced: String = raw
            .chars()
            .map(|letter| match letter {
                '[' | ']' | ':' | '*' | '?' | '/' | '\\' => '_',
                other => other,
            })
            .collect();
        let trimmed = replaced.trim();
        let truncated: String = trimmed
            .chars()
            .take(ExportLimit::SheetName as usize)
            .collect();
        let base = if truncated.is_empty() {
            "Sheet".to_string()
        } else {
            truncated
        };
        if !self.has(&base) {
            return base;
        }
        let mut n: u32 = 2;
        loop {
            let suffix = format!(" {n}");
            let keep = (ExportLimit::SheetName as usize).saturating_sub(suffix.chars().count());
            let stem: String = base.chars().take(keep).collect();
            let candidate = format!("{stem}{suffix}");
            if !self.has(&candidate) {
                return candidate;
            }
            n += 1;
        }
    }

    /// Whether a sheet has the name already, whatever its case.
    fn has(&self, name: &str) -> bool {
        let lower = name.to_lowercase();
        self.all
            .iter()
            .any(|table| table.name.to_lowercase() == lower)
    }
}

#[cfg(test)]
mod tests;
