//! Reading the other boxes' offers out of the Swarm's hivemind folder.

use super::super::Offer;
use super::HiveSwarm;
use crate::mesh_sign::Seal;

impl HiveSwarm {
    /// Every other box's offer that is signed by a trusted key, names the
    /// box it sits under, and was signed in the last few minutes.
    pub(super) fn heard(
        &self,
        now: i64,
        boxes: Vec<String>,
    ) -> anyhow::Result<Vec<(String, Offer)>> {
        let mut heard = Vec::new();
        for name in boxes {
            if name == self.box_name {
                continue;
            }
            let path = format!("{name}/swarm");
            let Some(text) = self.folder.read(&path)? else {
                continue;
            };
            let seal = self.folder.read(&format!("{path}.sig"))?;
            let Ok(signed) = Seal::verify(seal.as_deref(), &text, &self.trusted) else {
                tracing::debug!(box_name = %name, "swarm: an offer that does not verify");
                continue;
            };
            let fresh =
                signed.check_time(now, None).is_ok() && signed.at >= now - Self::fresh_secs();
            if signed.box_name != name || !fresh {
                continue;
            }
            if let Some(offer) = Offer::parse(&text) {
                heard.push((name, offer));
            }
        }
        Ok(heard)
    }
}
