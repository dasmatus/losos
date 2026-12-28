//! `manifest.json`, the member that says what a packed document holds.

use super::{ArchiveError, Kind, MemberName};
use crate::file_name::FileName;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// `manifest.json`. Unknown fields are ignored for forward compatibility.
#[derive(Debug, Clone, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(name, media), copy(kind), edit(media), build)]
pub struct Manifest {
    format: String,
    version: u32,
    kind: Kind,
    name: String,
    media: Vec<MediaEntry>,
}

/// One `media/<name>` picture listed in [`Manifest::media`].
#[derive(Debug, Clone, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, build)]
pub struct MediaEntry {
    name: String,
    mime: String,
    size: u64,
}

impl Manifest {
    pub(super) const fn expected_format() -> &'static str {
        "losos-office"
    }

    pub(super) const fn expected_version() -> u32 {
        1
    }

    /// The manifest, its format, version and names checked.
    pub(super) fn read(bytes: &[u8]) -> Result<Manifest, ArchiveError> {
        let manifest: Manifest = serde_json::from_slice(bytes)
            .map_err(|error| ArchiveError::BadManifest(error.to_string()))?;
        if manifest.format != Self::expected_format() {
            return Err(ArchiveError::BadManifest(format!(
                "format is {:?}, not {:?}",
                manifest.format,
                Self::expected_format()
            )));
        }
        if manifest.version != Self::expected_version() {
            return Err(ArchiveError::BadManifest(format!(
                "version is {}, not {}",
                manifest.version,
                Self::expected_version()
            )));
        }
        if !FileName::valid(&manifest.name) {
            return Err(ArchiveError::BadManifest(format!(
                "invalid document name {:?}",
                manifest.name
            )));
        }
        for entry in &manifest.media {
            if !MemberName::valid_media(&entry.name) {
                return Err(ArchiveError::BadManifest(format!(
                    "invalid media name {:?}",
                    entry.name
                )));
            }
        }
        Ok(manifest)
    }
}
