//! The time a volume's rules wait by, which the program that runs them has.

use core::fmt;
use core::future::Future;
use core::time::Duration;

/// The answer did not come in time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Late;

impl fmt::Display for Late {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("deadline has elapsed")
    }
}

impl core::error::Error for Late {}

/// A clock that futures wait on.
pub trait Clock: Send + Sync + 'static {
    /// Return once `wait` has passed.
    fn rest(wait: Duration) -> impl Future<Output = ()> + Send;

    /// What `work` comes to, or [`Late`] when it takes longer than `wait`.
    fn within<Work>(
        wait: Duration,
        work: Work,
    ) -> impl Future<Output = Result<Work::Output, Late>> + Send
    where
        Work: Future + Send,
        Work::Output: Send;
}
