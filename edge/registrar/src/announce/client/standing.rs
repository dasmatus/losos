//! How the box stands to the edge it calls: what the edge said, kept for
//! lososd, and whether lososd counts the box as joined.

use std::time::Duration;

use reqwest::StatusCode;
use tokio::time::Instant;

use super::{Announcer, Said};

impl Announcer<'_> {
    /// Leave the edge's answer for lososd.
    pub(super) fn said(&self, said: Said) {
        self.answer.keep(self.opts.answer_file().as_deref(), said);
    }

    /// The edge refused this box, or did not answer.
    pub(super) fn refused(&self, status: Option<StatusCode>) {
        self.said(Said::refused(self.opts.registrar_url(), status));
    }

    /// Whether lososd's marker says the box joined this edge.
    pub(in crate::announce) async fn joined(&self) -> bool {
        match self.opts.managed_file().as_deref() {
            Some(file) => tokio::fs::try_exists(file).await.unwrap_or(false),
            None => false,
        }
    }

    /// Wait for the next call, or until lososd says that the box joined this
    /// edge or left it: the edge's page shows that at once, not a heartbeat
    /// later.
    pub(in crate::announce) async fn rest(&self, wait: Duration) {
        let joined = self.joined().await;
        let end = Instant::now() + wait;
        while Instant::now() < end && self.joined().await == joined {
            tokio::time::sleep(Duration::from_secs(1).min(wait)).await;
        }
    }
}
