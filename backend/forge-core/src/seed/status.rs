//! The seed as the pages show it.

use super::Record;
use alloc::string::{String, ToString};
use serde::Serialize;

/// What the pages show: the record plus the live remote and whether a
/// fetch has landed.
#[derive(Debug, Clone, Serialize, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(name, owner, cloned, assigned, sync), build)]
pub struct Status {
    url: String,
    name: String,
    owner: Option<String>,
    cloned: bool,
    assigned: bool,
    error: Option<String>,
    origin: Option<String>,
    fetched: Option<String>,
    /// `waiting` (cloned, no owner yet), `ready`, `failed`, or `missing`.
    sync: String,
}

impl Status {
    #[must_use]
    pub fn of(record: Record, origin: Option<String>, fetched: Option<String>) -> Status {
        let sync = record.sync().to_string();
        Status {
            url: record.url().clone(),
            name: record.name().clone(),
            owner: record.owner().clone(),
            cloned: record.cloned(),
            assigned: record.assigned(),
            error: record.into_error(),
            origin,
            fetched,
            sync,
        }
    }
}
