//! The images an edge offers.

use super::{display_name_ok, image_id_ok, Catalogue, Image};
use crate::vms::DEFAULT_CATALOGUE;
use crate::vms::MAX_DISK_GIB;
use crate::vms::MAX_MEMORY_MIB;
use std::collections::BTreeSet;

impl Catalogue {
    /// Parse and check a catalogue.
    ///
    /// # Errors
    /// A sentence naming the first entry that is wrong.
    pub fn parse(text: &str) -> Result<Self, String> {
        let catalogue: Catalogue =
            serde_json::from_str(text).map_err(|e| format!("not a VM catalogue: {e}"))?;
        let mut seen = BTreeSet::new();
        for image in &catalogue.images {
            if !image_id_ok(&image.id) || image.id.starts_with("upl") {
                return Err(format!("image id {:?} is not valid", image.id));
            }
            if !seen.insert(image.id.as_str()) {
                return Err(format!("image id {:?} appears twice", image.id));
            }
            if !display_name_ok(&image.name) {
                return Err(format!("image {:?} has no usable name", image.id));
            }
            if !image.source.valid() {
                return Err(format!(
                    "image {:?}: the source must be an https:// or docker:// URL",
                    image.id
                ));
            }
            if image.min_disk_gib > MAX_DISK_GIB {
                return Err(format!("image {:?} needs too large a disk", image.id));
            }
            if image.min_memory_mib > MAX_MEMORY_MIB {
                return Err(format!("image {:?} needs too much memory", image.id));
            }
        }
        if catalogue.images.is_empty() {
            return Err("the catalogue offers no image".to_string());
        }
        Ok(catalogue)
    }

    /// The built-in catalogue, or the operator's file.
    ///
    /// # Errors
    /// The file cannot be read or is not a valid catalogue.
    pub fn load(path: Option<&str>) -> Result<Self, String> {
        match path {
            None => Self::parse(DEFAULT_CATALOGUE),
            Some(p) => {
                let text = std::fs::read_to_string(p).map_err(|e| format!("read {p}: {e}"))?;
                Self::parse(&text)
            }
        }
    }

    #[must_use]
    pub fn image(&self, id: &str) -> Option<&Image> {
        self.images.iter().find(|i| i.id == id)
    }
}
