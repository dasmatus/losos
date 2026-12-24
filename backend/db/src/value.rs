//! One value of a table, as SQLite has them.

/// A value read from or written to a table.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Integer(i64),
    Real(f64),
    Text(String),
    Blob(Vec<u8>),
}

impl Value {
    /// What the value is, for an error.
    pub(crate) fn kind(&self) -> &'static str {
        match self {
            Self::Null => "null",
            Self::Integer(_) => "an integer",
            Self::Real(_) => "a real",
            Self::Text(_) => "text",
            Self::Blob(_) => "a blob",
        }
    }
}

impl From<turso::Value> for Value {
    fn from(value: turso::Value) -> Self {
        match value {
            turso::Value::Null => Self::Null,
            turso::Value::Integer(number) => Self::Integer(number),
            turso::Value::Real(number) => Self::Real(number),
            turso::Value::Text(text) => Self::Text(text),
            turso::Value::Blob(bytes) => Self::Blob(bytes),
        }
    }
}

impl From<Value> for turso::Value {
    fn from(value: Value) -> Self {
        match value {
            Value::Null => Self::Null,
            Value::Integer(number) => Self::Integer(number),
            Value::Real(number) => Self::Real(number),
            Value::Text(text) => Self::Text(text),
            Value::Blob(bytes) => Self::Blob(bytes),
        }
    }
}
