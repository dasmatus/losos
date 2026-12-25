//! The log of what moderators did, a JSON line each.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use super::Limit;

/// One line of the log.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub at: u64,
    pub by: String,
    pub action: String,
    #[serde(default)]
    pub about: Option<String>,
    #[serde(default)]
    pub detail: String,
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
mod tests {
    use super::Entry;
    use alloc::format;

    #[test]
    fn the_log_is_read_newest_first_past_a_broken_line() {
        let first = Entry::new(1, "mo", "mute", Some("eva"), &"x".repeat(400));
        let last = Entry::new(2, "mo", "unmute", Some("eva"), "");
        let log = format!("{}\nhalf a li\n{}\n", first.line(), last.line());
        assert_eq!(first.detail.len(), 300);
        assert_eq!(Entry::newest(&log, 9), [last.clone(), first]);
        assert_eq!(Entry::newest(&log, 1), [last]);
    }
}
