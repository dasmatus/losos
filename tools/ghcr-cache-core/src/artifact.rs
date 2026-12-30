//! One published store path: its narinfo, and where its NAR lies.

use alloc::string::{String, ToString};

use crate::{manifest::Manifest, narinfo::NarInfo};

/// What answers both of Nix's requests for one store path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Artifact {
    narinfo: String,
    nar_name: String,
    nar_digest: String,
    nar_size: u64,
}

impl Artifact {
    /// Joins a published narinfo with its manifest. None when the narinfo
    /// names no usable NAR, or one the manifest does not hold.
    #[must_use]
    pub fn from_published(hash: &str, narinfo: &str, manifest: &Manifest) -> Option<Artifact> {
        let published = NarInfo::parse(narinfo)?;
        let nar = manifest.layer(published.nar_name())?;
        Some(Artifact {
            narinfo: published.served_as(hash),
            nar_name: published.nar_name().to_string(),
            nar_digest: nar.digest().to_string(),
            nar_size: nar.size(),
        })
    }

    /// The narinfo as served, its `URL:` in this cache's layout.
    #[must_use]
    pub fn narinfo(&self) -> &str {
        &self.narinfo
    }

    #[must_use]
    pub fn nar_name(&self) -> &str {
        &self.nar_name
    }

    #[must_use]
    pub fn nar_digest(&self) -> &str {
        &self.nar_digest
    }

    #[must_use]
    pub fn nar_size(&self) -> u64 {
        self.nar_size
    }
}
