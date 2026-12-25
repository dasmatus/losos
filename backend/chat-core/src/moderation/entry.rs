//! The log of what moderators did, a JSON line each.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use super::Limit;

/// One line of the log.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(action, detail), take(action))]
pub struct Entry {
    at: u64,
    by: String,
    action: String,
    #[serde(default)]
    about: Option<String>,
    #[serde(default)]
    detail: String,
}

impl Entry {
    /// A line, its detail cut to what a reason may be.
    #[must_use]
    pub fn new(at: u64, by: &str, action: &str, about: Option<&str>, detail: &str) -> Self {
        Entry {
            at,
            by: by.to_string(),
            action: action.to_string(),
            about: about.map(str::to_string),
            detail: detail.chars().take(Limit::Reason.value()).collect(),
        }
    }

    /// The line as the log keeps it, without its line break.
    #[must_use]
    pub fn line(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// The newest `count` lines of a log, newest first; a line that does
    /// not read is passed over.
    #[must_use]
    pub fn newest(log: &str, count: usize) -> Vec<Entry> {
        log.lines()
            .rev()
            .filter_map(|line| serde_json::from_str(line).ok())
            .take(count)
            .collect()
    }
}

#[cfg(test)]
mod tests;
