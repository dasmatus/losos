//! The pictures a JSON Canvas names: its picture file cards and the
//! backgrounds of its groups.

use super::PictureSources;
use crate::package::MemberName;
use crate::picture::PictureType;
use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde_json::{Map, Value};

/// Finds and rewrites the pictures of one canvas.
pub struct CanvasPictures;

impl CanvasPictures {
    /// The key of a node that holds a picture's path, if it can hold one.
    fn key(node: &Map<String, Value>) -> Option<&'static str> {
        match node.get("type")?.as_str()? {
            "file" => Some("file"),
            "group" => Some("background"),
            _ => None,
        }
    }

    fn picture(node: &Value) -> Option<&str> {
        let node = node.as_object()?;
        let path = node.get(Self::key(node)?)?.as_str()?;
        (PictureSources::plain_relative(path) && PictureType::is_picture(path)).then_some(path)
    }

    /// Every picture path once: those already inside a package first, so
    /// they keep their names, then the others in order. Empty when the
    /// document is not a canvas.
    #[must_use]
    pub fn collect(document: &str) -> Vec<String> {
        let Ok(canvas) = serde_json::from_str::<Value>(document) else {
            return Vec::new();
        };
        let mut out: Vec<String> = Vec::new();
        for path in Self::nodes(&canvas).iter().filter_map(Self::picture) {
            if !out.iter().any(|seen| seen == path) {
                out.push(path.to_string());
            }
        }
        out.sort_by_key(|path| !path.starts_with(MemberName::media_prefix()));
        out
    }

    /// `document` with every picture that is a key of `map` named by where
    /// it is in the package, `media/<name>`. Untouched when none is.
    #[must_use]
    pub fn rewrite(document: &str, map: &BTreeMap<String, String>) -> String {
        let unchanged = || document.to_string();
        let Ok(mut canvas) = serde_json::from_str::<Value>(document) else {
            return unchanged();
        };
        let mut changed = false;
        let nodes = canvas.get_mut("nodes").and_then(Value::as_array_mut);
        for node in nodes.into_iter().flatten() {
            let Some(name) = Self::picture(node).and_then(|path| map.get(path)) else {
                continue;
            };
            let Some(fields) = node.as_object_mut() else {
                continue;
            };
            if let Some(key) = Self::key(fields) {
                let inside = MemberName::media(name);
                changed |= fields.get(key).and_then(Value::as_str) != Some(inside.as_str());
                fields.insert(key.to_string(), inside.into());
            }
        }
        if !changed {
            return unchanged();
        }
        // Laid out as Diagrams writes it, so opening the file changes nothing.
        serde_json::to_string_pretty(&canvas).map_or_else(|_| unchanged(), |text| text + "\n")
    }

    fn nodes(canvas: &Value) -> &[Value] {
        canvas
            .get("nodes")
            .and_then(Value::as_array)
            .map_or(&[], Vec::as_slice)
    }
}

#[cfg(test)]
mod tests;
