//! The paired boxes as the Hive section lists them (`peers` on the
//! control socket): each one's name, the address its link answers on and
//! its key's fingerprint, the one the edge's `candidates` name.

use losos_hivemind::Error;

use crate::edge::Fingerprint;
use crate::service::Service;

impl Service {
    /// Every paired box as three tab-separated words, sorted by name.
    ///
    /// # Errors
    /// [`Error::Storage`] when the index does not answer.
    pub async fn roster(&self) -> Result<String, Error> {
        let mut peers = self.index.peers().await.map_err(|_| Error::Storage)?;
        peers.sort_by(|a, b| a.name.cmp(&b.name));
        let words: Vec<String> = peers
            .iter()
            .map(|p| format!("{}\t{}\t{}", p.name, p.url, Fingerprint::of(&p.public)))
            .collect();
        Ok(words.join("\t"))
    }
}
