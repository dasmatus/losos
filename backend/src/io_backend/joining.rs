//! Joining the local gateway an administrator connected the box to, as soon
//! as the gateway answers that it took the box (`$LOSOS_EDGE_ANSWER_FILE`,
//! `losos-registrar announce`).

use super::IoLosos;
use crate::edge::{EdgeAnswer, EdgeStatus};
use crate::losos::Managed;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Where the announce loop keeps the edge's last answer.
pub(super) struct AnswerPath;

impl AnswerPath {
    fn file() -> Option<PathBuf> {
        std::env::var_os("LOSOS_EDGE_ANSWER_FILE")
            .filter(|path| !path.is_empty())
            .map(PathBuf::from)
    }

    fn text() -> Option<String> {
        std::fs::read_to_string(Self::file()?).ok()
    }

    /// Forget it: the units are about to dial another edge, or none.
    pub(super) fn clear() {
        if let Some(file) = Self::file() {
            let _ = std::fs::remove_file(file);
        }
    }
}

impl IoLosos {
    /// What the edge last said to this box.
    pub(super) fn gateway_answer() -> Option<EdgeAnswer> {
        EdgeAnswer::parse(&AnswerPath::text()?)
    }

    /// Write down the gateway the box joined, if `status` and its answer say
    /// so, and tell the announce loop.
    pub(super) fn join_gateway(&self, status: &EdgeStatus) {
        let picked = self.picked();
        if let Err(error) = self.serialized(|l| Managed::join(l, status, &picked)) {
            tracing::warn!(?error, "could not write down the gateway this box joined");
        }
        self.publish_managed();
    }

    /// Wait for the next scan, and act on each new answer of the gateway
    /// meanwhile, so that Connect is done within seconds and the Mesh page
    /// follows.
    pub(super) fn listen_to_gateway(&self, wait: Duration) {
        let end = Instant::now() + wait;
        let mut heard = None;
        while Instant::now() < end {
            let answer = AnswerPath::text();
            if answer != heard {
                self.join_gateway(&self.edge_cached());
                self.notify_edge();
                heard = answer;
            }
            std::thread::sleep(Duration::from_secs(1));
        }
    }
}
