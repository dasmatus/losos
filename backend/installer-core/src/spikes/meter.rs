//! Use of memory and of the processor, in percent.

/// Turns the kernel's counts into a share of the machine.
pub struct Meter;

impl Meter {
    /// The share of memory in use; none when the machine has no `total`.
    #[must_use]
    pub fn memory(total: u64, available: u64) -> Option<u64> {
        (total > 0).then(|| (total.saturating_sub(available)) * 100 / total)
    }

    /// The share of the processor in use between two readings of its busy
    /// and total time; 0 when one is missing or no time passed.
    #[must_use]
    pub fn processor(before: Option<(u64, u64)>, after: Option<(u64, u64)>) -> u64 {
        match (before, after) {
            (Some((busy_then, total_then)), Some((busy_now, total_now)))
                if total_now > total_then =>
            {
                (busy_now - busy_then) * 100 / (total_now - total_then)
            }
            _ => 0,
        }
    }
}

#[cfg(test)]
mod tests;
