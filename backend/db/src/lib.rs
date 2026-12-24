//! Tables for LosOS's services. A box's own data is a file in SQLite's
//! format, read and written by Turso's engine inside the service. The
//! calls block and are named as `rusqlite` names them, so a service moves
//! over by changing its imports.

mod beside;
mod carry;
mod connection;
mod copy;
mod error;
mod from_sql;
mod guard;
mod header;
mod idle;
mod kept;
mod log;
mod open;
mod params;
mod row;
mod rows;
mod statement;
mod to_sql;
mod transaction;
mod value;
mod wait;

pub use carry::Carried;
pub use connection::Connection;
pub use copy::Copied;
pub use error::{Error, OptionalExtension, Result};
pub use from_sql::FromSql;
pub use open::Open;
pub use params::{Params, ParamsFromIter};
pub use row::{ColumnAt, Row};
pub use rows::{MappedRows, Rows};
pub use statement::Statement;
pub use to_sql::ToSql;
pub use transaction::{Transaction, TransactionBehavior};
pub use value::Value;

/// The values of a statement's `?1`, `?2` and so on, of any types.
#[macro_export]
macro_rules! params {
    () => { &[] as &[&dyn $crate::ToSql] };
    ($($value:expr),+ $(,)?) => { &[$(&$value as &dyn $crate::ToSql),+] as &[&dyn $crate::ToSql] };
}
