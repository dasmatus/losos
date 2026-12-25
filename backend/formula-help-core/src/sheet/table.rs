//! What a formula can name: the sheet's columns and its rows.

use alloc::{string::ToString, vec::Vec};

use serde_json::Value;

use super::column::Column;

/// The sheet around a formula.
#[derive(Debug, Clone, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(copy(last))]
pub struct Table {
    columns: Vec<Column>,
    /// The last row, counted from 1.
    last: usize,
}

impl Table {
    /// `{"columns": [{"name", "formulas", "text"}, …], "last": 40}`. What is missing
    /// is empty.
    #[must_use]
    pub fn read(json: &str) -> Table {
        let read: Value = serde_json::from_str(json).unwrap_or_default();
        let columns = read.get("columns").and_then(Value::as_array);
        let columns = columns.into_iter().flatten().enumerate();
        let columns = columns.map(|(place, column)| {
            let name = column["name"].as_str().unwrap_or_default();
            let formulas = column["formulas"].as_bool().unwrap_or_default();
            let text = column["text"].as_bool().unwrap_or_default();
            Column::new(name.to_string(), Column::letters(place), formulas, text)
        });
        let last = read.get("last").and_then(Value::as_u64);
        Table {
            columns: columns.collect(),
            last: last
                .and_then(|last| usize::try_from(last).ok())
                .unwrap_or(1),
        }
    }

    /// The columns a formula can read.
    pub(crate) fn readable(&self) -> impl Iterator<Item = &Column> {
        self.columns.iter().filter(|column| !column.formulas())
    }

    /// The column a formula means by a name, as the box looks it up: a
    /// letter as it is, then a name as it is, then either in any case.
    pub(crate) fn named(&self, name: &str) -> Option<&Column> {
        let find = |means: &dyn Fn(&Column) -> bool| self.columns.iter().find(|one| means(one));
        find(&|column| column.letter() == name)
            .or_else(|| find(&|column| column.name() == name))
            .or_else(|| find(&|column| column.name().eq_ignore_ascii_case(name)))
            .or_else(|| find(&|column| column.letter().eq_ignore_ascii_case(name)))
    }

    /// A name and the row after it: `Price3` is `Price` and 3.
    pub(crate) fn split(name: &str) -> (&str, Option<usize>) {
        let column = name.trim_end_matches(|letter: char| letter.is_ascii_digit());
        (column, name[column.len()..].parse().ok())
    }
}
