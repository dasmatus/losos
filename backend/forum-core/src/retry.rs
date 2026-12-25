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

#[test]
fn waits_double_up_to_half_a_day_and_end() {
    assert_eq!(Retry::wait(-1), Some(60));
    assert_eq!(Retry::wait(0), Some(60));
    assert_eq!(Retry::wait(1), Some(120));
    assert_eq!(Retry::wait(9), Some(30_720));
    assert_eq!(Retry::wait(10), Some(43_200));
    assert_eq!(Retry::wait(11), Some(43_200));
    assert_eq!(Retry::wait(12), None);
}
