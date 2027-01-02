//! What a report shows of a problem.

use super::{utc, RebuildLog};
use alloc::{format, string::String, vec::Vec};

/// What was read about a problem when its report was written.
#[derive(Debug, Clone, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, with(journal, rebuild), build)]
pub struct Evidence {
    /// `systemctl show`'s lines that say how the unit is and how it ended.
    state: Vec<String>,
    /// The unit's journal around the problem, or the kernel's, oldest first.
    journal: Vec<String>,
    /// How often, and when first and last, in seconds since the epoch.
    count: u64,
    first: u64,
    last: u64,
    /// The rebuild that failed because of the problem, if one did.
    rebuild: Option<RebuildLog>,
}

impl Evidence {
    /// The report's words for how often it happened, and when.
    pub(super) fn times(&self) -> String {
        if self.count > 1 {
            format!(
                "It happened {} times, first at {} and last at {}.\n\n",
                self.count,
                utc(self.first),
                utc(self.last)
            )
        } else if self.last > 0 {
            format!("It happened at {}.\n\n", utc(self.last))
        } else {
            String::new()
        }
    }
}
