//! The rows of an answer, read one at a time.

use crate::wait::Wait;
use crate::{Error, Result, Row, Value};
use std::marker::PhantomData;
use std::rc::Rc;

/// An answer being read. Dropping it lets go of the read it holds; what a
/// changing statement still had to do is done first.
#[derive(losos_fields::Fields)]
#[fields(build)]
pub struct Rows<'stmt> {
    inner: turso::Rows,
    statement: &'stmt mut turso::Statement,
    names: Rc<[String]>,
    changes: bool,
    ended: bool,
}

impl<'stmt> Rows<'stmt> {
    /// The next row, or none after the last.
    ///
    /// # Errors
    /// The engine's.
    pub fn advance(&mut self) -> Result<Option<Row<'stmt>>> {
        if self.ended {
            return Ok(None);
        }
        let found = match Wait::on(self.inner.next()) {
            Ok(found) => found,
            Err(error) => {
                self.ended = true;
                return Err(error.into());
            }
        };
        let Some(found) = found else {
            self.ended = true;
            return Ok(None);
        };
        let values = (0..found.column_count())
            .map(|place| found.get_value(place).map(Value::from))
            .collect::<std::result::Result<_, _>>()?;
        Ok(Some(
            Row::build()
                .values(values)
                .names(Rc::clone(&self.names))
                .held(PhantomData)
                .done(),
        ))
    }
}

impl Drop for Rows<'_> {
    fn drop(&mut self) {
        while self.changes && !self.ended {
            if !matches!(Wait::on(self.inner.next()), Ok(Some(_))) {
                self.ended = true;
            }
        }
        // Best effort: a failed reset shows again at the next use.
        let _ = self.statement.reset();
    }
}

/// [`Rows`] through a function.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub struct MappedRows<'stmt, Read> {
    rows: Rows<'stmt>,
    read: Read,
}

impl<Out, Fail, Read> Iterator for MappedRows<'_, Read>
where
    Fail: From<Error>,
    Read: FnMut(&Row<'_>) -> std::result::Result<Out, Fail>,
{
    type Item = std::result::Result<Out, Fail>;

    fn next(&mut self) -> Option<Self::Item> {
        match self.rows.advance() {
            Ok(Some(row)) => Some((self.read)(&row)),
            Ok(None) => None,
            Err(error) => Some(Err(error.into())),
        }
    }
}
