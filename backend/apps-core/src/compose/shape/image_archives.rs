//! The images an app brings with it, already built.

use crate::apps::Refusal;
use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use serde_json::Value;

/// The archives `x-losos.images` lists.
pub(super) struct ImageArchives;

impl ImageArchives {
    /// The image archives `x-losos.images` names, each in the Nix store.
    pub(super) fn read(meta: &Value) -> Result<Vec<String>, Refusal> {
        let mut images = Vec::new();
        let Some(list) = meta.get("images") else {
            return Ok(images);
        };
        let Some(list) = list.as_array() else {
            return Refusal::because("x-losos.images must be a list of image archives.");
        };
        for archive in list {
            let Some(path) = archive.as_str() else {
                return Refusal::because("x-losos.images must be a list of image archives.");
            };
            if !path.starts_with("/nix/store/") || path.contains("..") || path.contains('\n') {
                return Refusal::because(format!(
                    "The image archive {path} is not in the Nix store, which is the only place \
                     this box loads one from."
                ));
            }
            images.push(path.to_string());
        }
        Ok(images)
    }
}
