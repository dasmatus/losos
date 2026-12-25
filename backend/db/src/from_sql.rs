//! What a table's values may be read as.

use crate::Value;

/// A Rust value read out of a table; the error says what does not fit.
pub trait FromSql: Sized {
    /// # Errors
    /// What the value is instead.
    fn from_sql(value: &Value) -> std::result::Result<Self, String>;
}

impl FromSql for i64 {
    fn from_sql(value: &Value) -> std::result::Result<Self, String> {
        match value {
            Value::Integer(number) => Ok(*number),
            other => Err(format!("{} where a whole number belongs", other.kind())),
        }
    }
}

macro_rules! smaller_numbers {
    ($($number:ty),+) => { $(impl FromSql for $number {
        fn from_sql(value: &Value) -> std::result::Result<Self, String> {
            i64::from_sql(value).and_then(|number| Self::try_from(number).map_err(|e| e.to_string()))
        }
    })+ };
}
smaller_numbers!(i8, i16, i32, u8, u16, u32);

impl FromSql for bool {
    fn from_sql(value: &Value) -> std::result::Result<Self, String> {
        i64::from_sql(value).map(|number| number != 0)
    }
}

impl FromSql for f64 {
    fn from_sql(value: &Value) -> std::result::Result<Self, String> {
        match value {
            Value::Real(number) => Ok(*number),
            Value::Integer(number) => number
                .to_string()
                .parse()
                .map_err(|_| "a number too large".to_owned()),
            other => Err(format!("{} where a number belongs", other.kind())),
        }
    }
}

impl FromSql for String {
    fn from_sql(value: &Value) -> std::result::Result<Self, String> {
        match value {
            Value::Text(text) => Ok(text.clone()),
            other => Err(format!("{} where text belongs", other.kind())),
        }
    }
}

impl FromSql for Vec<u8> {
    fn from_sql(value: &Value) -> std::result::Result<Self, String> {
        match value {
            Value::Blob(bytes) => Ok(bytes.clone()),
            other => Err(format!("{} where bytes belong", other.kind())),
        }
    }
}

impl<const SIZE: usize> FromSql for [u8; SIZE] {
    fn from_sql(value: &Value) -> std::result::Result<Self, String> {
        let bytes = Vec::<u8>::from_sql(value)?;
        let size = bytes.len();
        bytes
            .try_into()
            .map_err(|_| format!("{size} bytes where {SIZE} belong"))
    }
}

impl FromSql for Value {
    fn from_sql(value: &Value) -> std::result::Result<Self, String> {
        Ok(value.clone())
    }
}

impl<Inner: FromSql> FromSql for Option<Inner> {
    fn from_sql(value: &Value) -> std::result::Result<Self, String> {
        match value {
            Value::Null => Ok(None),
            some => Inner::from_sql(some).map(Some),
        }
    }
}
