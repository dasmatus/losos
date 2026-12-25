//! The edge an install medium carries for the box
//! (`nixosConfigurations.iso-demo`). What the installer writes about it is
//! `EdgeChoice` in losos-installer-core.

use std::path::Path;

/// The edge the medium names.
pub struct MediumEdge;

impl MediumEdge {
    /// The edge named by the medium's credential `losos.edge-url`, if any.
    #[must_use]
    pub fn url() -> Option<String> {
        Self::credential_in(Path::new(&std::env::var_os("CREDENTIALS_DIRECTORY")?))
    }

    fn credential_in(dir: &Path) -> Option<String> {
        let url = std::fs::read_to_string(dir.join("losos.edge-url")).ok()?;
        Some(url.trim().to_string()).filter(|u| !u.is_empty())
    }
}

#[cfg(test)]
mod tests;
