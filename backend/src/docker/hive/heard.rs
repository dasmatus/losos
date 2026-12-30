//! The other boxes' offers, straight from the paired ones and out of the
//! signed folder.

use super::super::Offer;
use super::HiveSwarm;
use crate::autoprovision::BoxName;

impl HiveSwarm {
    /// Every other box's offer, once per box. A paired box's own word goes
    /// before what the folder has under that name: its link opened only for
    /// the key pinned at pairing, and it is of this moment.
    pub(super) fn heard(&self, mine: &Offer, now: i64) -> anyhow::Result<Vec<(String, Offer)>> {
        let mut heard: Vec<(String, Offer)> = Vec::new();
        for word in self.folder.hear()? {
            let Some((name, offer)) = Offer::heard(word.text()) else {
                continue;
            };
            let taken = name == self.box_name || heard.iter().any(|(known, _)| *known == name);
            if taken || BoxName::check(&name).is_err() {
                tracing::warn!(peer = %word.peer(), "swarm: a paired box says another's name, {name:?}");
                continue;
            }
            heard.push((name, offer));
        }
        if let Some(signing) = &self.signing {
            for (name, offer) in signing.exchange(&self.folder, &self.box_name, mine, now)? {
                if heard.iter().all(|(known, _)| *known != name) {
                    heard.push((name, offer));
                }
            }
        }
        Ok(heard)
    }
}
