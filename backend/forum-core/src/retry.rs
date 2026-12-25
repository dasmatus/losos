//! When a delivery that did not arrive is tried again.

/// The waits between two tries of one delivery.
pub struct Retry;

impl Retry {
    /// Seconds until the next try after `attempts` earlier ones: a little
    /// longer each time, and none after about two days of tries.
    #[must_use]
    pub fn wait(attempts: i64) -> Option<i64> {
        if attempts >= 12 {
            return None;
        }
        let wait = 60_i64 << attempts.clamp(0, 11);
        Some(wait.min(12 * 3600))
    }
}

#[cfg(test)]
mod tests;
