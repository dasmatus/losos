//! What a report shows of a problem.

use alloc::{string::String, vec::Vec};

/// What was read about a problem when its report was written.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Evidence {
    /// `systemctl show`'s lines that say how the unit is and how it ended.
    pub state: Vec<String>,
    /// The unit's journal around the problem, or the kernel's, oldest first.
    pub journal: Vec<String>,
    /// How often, and when first and last, in seconds since the epoch.
    pub count: u64,
    pub first: u64,
    pub last: u64,
}
