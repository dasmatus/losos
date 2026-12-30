//! The signed half of the exchange, on a box that trusts mesh keys
//! (`losos.autoprovision.trustedKeys`): the offer lies in a hivemind folder
//! every paired box passes on, so only a trusted signature counts there.

use super::super::Offer;
use crate::autoprovision::{Mesh as Mirror, MeshVar};
use crate::mesh_folder::MeshFolder;
use crate::mesh_sign::{MeshKey, Seal};
use anyhow::Context as _;

/// This box's key and the ones it believes.
pub(super) struct Signing {
    key: MeshKey,
    trusted: Vec<String>,
}

impl Signing {
    /// `None` on a box that trusts nobody's key.
    pub(super) fn from_env() -> anyhow::Result<Option<Self>> {
        let trusted = Mirror::keys_from(MeshVar::TrustedKeys.value().as_deref());
        if trusted.is_empty() {
            return Ok(None);
        }
        let key_file = std::env::var_os("LOSOS_MESH_KEY_FILE")
            .context("the signed Swarm exchange needs the mesh key (LOSOS_MESH_KEY_FILE)")?;
        let key = MeshKey::from_hex(&std::fs::read_to_string(key_file)?)?;
        Ok(Some(Self { key, trusted }))
    }

    /// Write this box's offer into the folder and read the other boxes':
    /// each signed by a trusted key in the last few minutes, and naming the
    /// box it sits under.
    pub(super) fn exchange(
        &self,
        folder: &MeshFolder,
        own: &str,
        mine: &Offer,
        now: i64,
    ) -> anyhow::Result<Vec<(String, Offer)>> {
        // Share first: a write to a folder hivemind was not told is shared
        // makes it a person's hive, and every later share is refused.
        let boxes = folder.boxes()?;
        let text = mine.text()?;
        folder.write(&format!("{own}/swarm"), &text)?;
        let seal = self.key.seal(&text, own, now);
        folder.write(&format!("{own}/swarm.sig"), &seal)?;
        let mut heard = Vec::new();
        for name in boxes.into_iter().filter(|name| name != own) {
            if let Some(offer) = self.read(folder, &name, now)? {
                heard.push((name, offer));
            }
        }
        Ok(heard)
    }

    fn read(&self, folder: &MeshFolder, name: &str, now: i64) -> anyhow::Result<Option<Offer>> {
        let path = format!("{name}/swarm");
        let Some(text) = folder.read(&path)? else {
            return Ok(None);
        };
        let seal = folder.read(&format!("{path}.sig"))?;
        let Ok(signed) = Seal::verify(seal.as_deref(), &text, &self.trusted) else {
            tracing::debug!(box_name = %name, "swarm: an offer that does not verify");
            return Ok(None);
        };
        let fresh = signed.check_time(now, None).is_ok() && Offer::is_fresh(signed.at(), now);
        if signed.box_name() != name || !fresh {
            return Ok(None);
        }
        Ok(Offer::parse(&text))
    }
}
