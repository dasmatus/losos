//! The paired boxes as the Hive section lists them (`peers` on the
//! control socket): each one's name, the address its link answers on and
//! its key's fingerprint, the one the edge's `candidates` name.

use losos_hivemind::Error;
use losos_hivemind_server_core::roster::Roster;

use crate::service::Service;

impl Service {
    /// Every paired box as three tab-separated words, sorted by name.
    ///
    /// # Errors
    /// [`Error::Storage`] when the index does not answer.
    pub async fn roster(&self) -> Result<String, Error> {
        let peers = self.index().peers().await.map_err(|_| Error::Storage)?;
        Ok(Roster::words(peers))
    }
}
