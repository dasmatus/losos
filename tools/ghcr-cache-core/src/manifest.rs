//! The OCI manifest of one published store path.

use alloc::{string::String, vec::Vec};

use serde::Deserialize;

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
struct Annotations {
    #[serde(default, rename = "org.opencontainers.image.title")]
    title: String,
}

/// One file of the artifact, as the registry stores it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Layer {
    #[serde(default)]
    annotations: Annotations,
    digest: String,
    size: u64,
}

impl Layer {
    fn has_real_digest(&self) -> bool {
        self.digest.strip_prefix("sha256:").is_some_and(|hex| {
            hex.len() == 64 && hex.bytes().all(|digit| digit.is_ascii_hexdigit())
        })
    }

    #[must_use]
    pub fn digest(&self) -> &str {
        &self.digest
    }

    #[must_use]
    pub fn size(&self) -> u64 {
        self.size
    }
}

/// The titled files of one artifact: `<hash>.narinfo` and its NAR.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Manifest {
    layers: Vec<Layer>,
}

impl Manifest {
    /// The media type to ask the registry for.
    #[must_use]
    pub fn media_type() -> &'static str {
        "application/vnd.oci.image.manifest.v1+json"
    }

    /// Reads a manifest. None when it is not one.
    #[must_use]
    pub fn parse(body: &[u8]) -> Option<Manifest> {
        serde_json::from_slice(body).ok()
    }

    /// The layer published under this file name.
    #[must_use]
    pub fn layer(&self, title: &str) -> Option<&Layer> {
        self.layers
            .iter()
            .find(|layer| layer.annotations.title == title && layer.has_real_digest())
    }
}
