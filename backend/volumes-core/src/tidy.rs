//! Clearing leftovers from a box: its copies of volumes that were deleted
//! while it was off or too slow to answer.

use crate::link::Link as _;
use crate::message::{Reply, Request};
use crate::placing::{Places, Reach};

impl<Way: Reach> Places<Way> {
    /// Delete this box's copies of volumes that most of their boxes were
    /// told to delete.
    pub async fn tidy(&self) {
        let me = self.link(self.me().name());
        let Ok(answer) = me.ask_soon(Request::List).await else {
            return;
        };
        let Reply::Volumes { records } = answer.head() else {
            return;
        };
        for record in records {
            if self.was_deleted(record).await {
                tracing::info!("{}: clearing a copy of a deleted volume", record.name());
                // The other boxes see to theirs: what this one was told may
                // not be so for them.
                self.drop_on(record, [self.me().name()]).await;
            }
        }
    }
}
