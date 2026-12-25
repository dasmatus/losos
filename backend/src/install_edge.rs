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
mod tests {
    use super::MediumEdge;

    #[test]
    fn the_credential_is_the_edge_or_nothing() {
        let dir = std::env::temp_dir().join(format!("losos-edge-url-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(MediumEdge::credential_in(&dir), None);
        std::fs::write(dir.join("losos.edge-url"), "\n").unwrap();
        assert_eq!(MediumEdge::credential_in(&dir), None);
        std::fs::write(dir.join("losos.edge-url"), "https://edge.test\n").unwrap();
        assert_eq!(
            MediumEdge::credential_in(&dir).as_deref(),
            Some("https://edge.test")
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
