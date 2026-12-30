//! The OCI manifest of one published store path.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};

use serde_json::Value;

/// One file of the artifact, as the registry stores it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layer {
    title: String,
    digest: String,
    size: u64,
}

impl Layer {
    fn from_json(layer: &Value) -> Option<Layer> {
        let digest = layer.get("digest")?.as_str()?;
        let hex = digest.strip_prefix("sha256:")?;
        if hex.len() != 64 || !hex.bytes().all(|digit| digit.is_ascii_hexdigit()) {
            return None;
        }
        let title = layer
            .get("annotations")?
            .get("org.opencontainers.image.title")?
            .as_str()?;
        Some(Layer {
            title: title.to_string(),
            digest: digest.to_string(),
            size: layer.get("size")?.as_u64()?,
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
#[derive(Clone, Debug, PartialEq, Eq)]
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
        let manifest: Value = serde_json::from_slice(body).ok()?;
        let layers = manifest.get("layers")?.as_array()?;
        Some(Manifest {
            layers: layers.iter().filter_map(Layer::from_json).collect(),
        })
    }

    /// The layer published under this file name.
    #[must_use]
    pub fn layer(&self, title: &str) -> Option<&Layer> {
        self.layers.iter().find(|layer| layer.title == title)
    }
}
