//! A rebuild that a problem made fail.

use super::Event;
use alloc::string::String;
use losos_report::problem::{Kind, Rebuild};
use serde::{Deserialize, Serialize};

/// One run of a rebuild's unit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get)]
#[serde(rename_all = "camelCase")]
pub struct Stopped {
    unit: String,
    /// systemd's ID of the run, which its journal lines carry.
    invocation: String,
}

impl Stopped {
    /// Whether `event` is a rebuild that failed.
    pub(super) fn is_rebuild(event: &Event) -> bool {
        let unit = event.problem().unit().as_deref();
        event.problem().kind() == Kind::Failed && unit.is_some_and(Rebuild::runs_in)
    }

    /// The run `event` is about, when systemd said which one.
    pub(super) fn of(event: &Event) -> Option<Stopped> {
        let invocation = event.invocation().clone()?;
        let hex = |id: &str| id.len() == 32 && id.bytes().all(|b| b.is_ascii_hexdigit());
        Some(Stopped {
            unit: event.problem().unit().clone()?,
            invocation: Some(invocation).filter(|id| hex(id))?,
        })
    }
}
