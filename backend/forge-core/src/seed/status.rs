//! The seed as the pages show it.

use super::Record;
use alloc::string::{String, ToString};
use serde::Serialize;

/// What the pages show: the record plus the live remote and whether a
/// fetch has landed.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Status {
    pub url: String,
    pub name: String,
    pub owner: Option<String>,
    pub cloned: bool,
    pub assigned: bool,
    pub error: Option<String>,
    pub origin: Option<String>,
    pub fetched: Option<String>,
    /// `waiting` (cloned, no owner yet), `ready`, `failed`, or `missing`.
    pub sync: String,
}

impl Status {
    #[must_use]
    pub fn of(record: Record, origin: Option<String>, fetched: Option<String>) -> Status {
        let sync = record.sync().to_string();
        Status {
            url: record.url,
            name: record.name,
            owner: record.owner,
            cloned: record.cloned,
            assigned: record.assigned,
            error: record.error,
            origin,
            fetched,
            sync,
        }
    }
}
