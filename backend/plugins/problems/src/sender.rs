//! Who wrote a journal entry. Any program may send the journal the fields
//! systemd describes a failure with, so an entry counts only when the fields
//! journald adds itself (the ones that begin with `_`) name a manager.

use alloc::format;
use serde_json::Value;

/// A systemd that reports on units.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sender {
    /// PID 1, which speaks for the box's services (`UNIT`).
    System,
    /// A person's own manager, which speaks for theirs (`USER_UNIT`).
    Person,
}

impl Sender {
    /// The manager that wrote `entry`, or `None` for any other program.
    #[must_use]
    pub fn of(entry: &Value) -> Option<Self> {
        let field = |name: &str| entry[name].as_str().unwrap_or_default();
        if field("_PID") == "1" {
            return Some(Self::System);
        }
        let own_manager = format!("user@{}.service", field("_UID"));
        (field("_SYSTEMD_UNIT") == own_manager && field("_SYSTEMD_USER_UNIT") == "init.scope")
            .then_some(Self::Person)
    }

    /// Whether `entry` may name a problem: a line of the kernel's, or one a
    /// manager wrote about a unit that is its own.
    #[must_use]
    pub fn vouches(entry: &Value) -> bool {
        if entry["_TRANSPORT"] == "kernel" {
            return true;
        }
        match Self::of(entry) {
            Some(Self::System) => true,
            Some(Self::Person) => entry["UNIT"].is_null() && !entry["USER_UNIT"].is_null(),
            None => false,
        }
    }
}

#[cfg(test)]
mod tests;
