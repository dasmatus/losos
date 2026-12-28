//! A scan answered by hand, for tests that have no LAN.

impl crate::io_backend::IoLosos {
    /// Take `status` for what the last scan found, for a test with no LAN.
    pub(crate) fn seen_edges(&self, status: crate::edge::EdgeStatus) {
        let mut edges = self.edge.lock().unwrap();
        *edges = Some(status);
    }
}
