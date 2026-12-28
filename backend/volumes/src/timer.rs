//! Tokio's clock, which this service's waits run on.

use std::future::Future;
use std::time::Duration;

use losos_volumes_core::clock::{Clock, Late};

/// [`Clock`] on tokio's timers.
pub struct Timer;

impl Clock for Timer {
    async fn rest(wait: Duration) {
        tokio::time::sleep(wait).await;
    }

    async fn within<Work>(wait: Duration, work: Work) -> Result<Work::Output, Late>
    where
        Work: Future + Send,
        Work::Output: Send,
    {
        tokio::time::timeout(wait, work).await.map_err(|_| Late)
    }
}
