//! `SEARCH` (RFC 5323 basicsearch) over the rows below its scope: the
//! comparisons, `and`, `or`, `not` and `is-collection`, on the properties a
//! client can sort and filter files by.

mod condition;
mod like;
mod query;
mod value;

pub use condition::Matcher;
pub use like::Like;
pub use query::{Query, Searched};
pub use value::{HttpDate, Row, Value};
