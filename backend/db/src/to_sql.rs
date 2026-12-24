//! What may be written to a table.

use crate::Value;
use std::borrow::Cow;
use std::rc::Rc;
use std::sync::Arc;

/// A Rust value as a table keeps it.
pub trait ToSql {
    fn to_sql(&self) -> Value;
}

macro_rules! whole_numbers {
    ($($number:ty),+) => { $(impl ToSql for $number {
        fn to_sql(&self) -> Value { Value::Integer(i64::from(*self)) }
    })+ };
}
whole_numbers!(bool, i8, i16, i32, i64, u8, u16, u32);

macro_rules! through {
    ($($holder:ty),+) => { $(impl<Inner: ToSql + ?Sized> ToSql for $holder {
        fn to_sql(&self) -> Value { (**self).to_sql() }
    })+ };
}
through!(&Inner, &mut Inner, Box<Inner>, Rc<Inner>, Arc<Inner>);

impl ToSql for f64 {
    fn to_sql(&self) -> Value {
        Value::Real(*self)
    }
}

impl ToSql for f32 {
    fn to_sql(&self) -> Value {
        Value::Real(f64::from(*self))
    }
}

impl ToSql for str {
    fn to_sql(&self) -> Value {
        Value::Text(self.to_owned())
    }
}

impl ToSql for String {
    fn to_sql(&self) -> Value {
        Value::Text(self.clone())
    }
}

impl ToSql for Cow<'_, str> {
    fn to_sql(&self) -> Value {
        Value::Text(self.clone().into_owned())
    }
}

impl ToSql for [u8] {
    fn to_sql(&self) -> Value {
        Value::Blob(self.to_vec())
    }
}

impl<const SIZE: usize> ToSql for [u8; SIZE] {
    fn to_sql(&self) -> Value {
        Value::Blob(self.to_vec())
    }
}

impl ToSql for Vec<u8> {
    fn to_sql(&self) -> Value {
        Value::Blob(self.clone())
    }
}

impl ToSql for Value {
    fn to_sql(&self) -> Value {
        self.clone()
    }
}

impl<Inner: ToSql> ToSql for Option<Inner> {
    fn to_sql(&self) -> Value {
        self.as_ref().map_or(Value::Null, ToSql::to_sql)
    }
}
