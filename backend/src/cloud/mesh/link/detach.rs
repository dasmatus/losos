//! Letting go of a file of another box.

use super::{lock, Link};
use losos_cloud_core::mesh::DocFrame;

impl Link {
    /// Stop carrying a document.
    pub fn detach(&self, name: &str) {
        if let Some(a) = lock(&self.docs).remove(name) {
            a.task.abort();
            a.doc.room().leave(a.peer);
        }
    }

    /// Every document whose name starts with `share/`.
    pub fn detach_share(&self, share: &str) {
        let names: Vec<String> = lock(&self.docs)
            .keys()
            .filter(|k| DocFrame::is_of(k, share))
            .cloned()
            .collect();
        for n in names {
            self.detach(&n);
        }
    }
}
