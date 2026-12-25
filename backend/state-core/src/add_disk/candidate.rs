//! A disk as the Storage pane lists it.

use super::{Probe, Refusal};
use alloc::string::{String, ToString};
use serde::Serialize;

/// One row of `GET /api/storage/disks`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Candidate {
    pub path: String,
    pub name: String,
    pub size_bytes: u64,
    pub model: Option<String>,
    pub serial: Option<String>,
    pub blank: bool,
    pub refusal: Option<Refusal>,
    pub reason: Option<String>,
}

impl Candidate {
    /// The row for `disk`, given why it is refused if it is.
    #[must_use]
    pub fn of(disk: &Probe, refusal: Option<Refusal>) -> Self {
        Candidate {
            path: disk.path.clone(),
            name: disk.path.trim_start_matches("/dev/").to_string(),
            size_bytes: disk.size,
            model: disk.model.as_ref().map(|m| m.trim().to_string()),
            serial: disk.serial.clone(),
            blank: refusal.is_none(),
            reason: refusal.as_ref().map(Refusal::sentence),
            refusal,
        }
    }
}
