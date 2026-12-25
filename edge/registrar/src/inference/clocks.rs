//! Time gone by without waiting, for tests of what a clock decides.

use super::Inference;

impl Inference {
    /// Move every group's clocks `secs` into the past, as if that much time
    /// had gone by.
    pub(crate) async fn backdate(&self, secs: u64) {
        let mut saved = self.saved.lock().await;
        for g in saved.groups.values_mut() {
            g.created_at = g.created_at.saturating_sub(secs);
            g.started_at = g.started_at.saturating_sub(secs);
            for since in g.missing.values_mut() {
                *since = since.saturating_sub(secs);
            }
            if let Some(i) = g.idle_since.as_mut() {
                *i = i.saturating_sub(secs);
            }
        }
    }
}
