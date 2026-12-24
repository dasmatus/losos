//! One row of an answer.

use crate::{Error, FromSql, Result, Value};
use std::marker::PhantomData;

/// A row, good until the next one is asked for.
pub struct Row<'rows> {
    pub(crate) values: Vec<Value>,
    pub(crate) names: std::rc::Rc<[String]>,
    pub(crate) held: PhantomData<&'rows ()>,
}

/// A column by its place or its name.
pub trait ColumnAt: Copy {
    fn place(self, names: &[String]) -> Option<usize>;
    fn label(self) -> String;
}

impl ColumnAt for usize {
    fn place(self, _names: &[String]) -> Option<usize> {
        Some(self)
    }
    fn label(self) -> String {
        self.to_string()
    }
}

impl ColumnAt for &str {
    fn place(self, names: &[String]) -> Option<usize> {
        names
            .iter()
            .position(|name| name.eq_ignore_ascii_case(self))
    }
    fn label(self) -> String {
        self.to_owned()
    }
}

impl Row<'_> {
    /// The value in `column`, as the type asked for.
    ///
    /// # Errors
    /// When there is no such column or its value is of another type.
    pub fn get<Column: ColumnAt, Out: FromSql>(&self, column: Column) -> Result<Out> {
        let value = column
            .place(&self.names)
            .and_then(|place| self.values.get(place))
            .ok_or_else(|| "no such column".to_owned());
        value.and_then(Out::from_sql).map_err(|why| Error::Column {
            column: column.label(),
            why,
        })
    }
}
