//! The few things read out of a package's index parts: tags, attributes and
//! relationships.

use super::escape::Escape;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// Scans XML text for tags.
pub(super) struct Xml;

impl Xml {
    /// `Id` to `Target` of a relationships part.
    pub(super) fn relationships(xml: &str) -> BTreeMap<String, String> {
        Self::tags_named(xml, "Relationship")
            .iter()
            .filter_map(|tag| {
                let id = Self::attr(tag, "Id")?;
                let target = Self::attr(tag, "Target")?;
                Some((id, target))
            })
            .collect()
    }

    /// Every tag whose name without its prefix is `local`, without brackets.
    pub(super) fn tags_named(xml: &str, local: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut rest = xml;
        while let Some(start) = rest.find('<') {
            rest = &rest[start + 1..];
            let Some(end) = rest.find('>') else {
                break;
            };
            let tag = &rest[..end];
            if Self::local_name(tag) == local {
                out.push(tag.to_string());
            }
            rest = &rest[end + 1..];
        }
        out
    }

    fn local_name(tag: &str) -> &str {
        let name = tag.strip_prefix('/').unwrap_or(tag);
        let name = name.split_whitespace().next().unwrap_or(name);
        let name = name.strip_suffix('/').unwrap_or(name);
        name.rsplit(':').next().unwrap_or(name)
    }

    pub(super) fn attr(tag: &str, name: &str) -> Option<String> {
        for quote in ['"', '\''] {
            let needle = format!("{name}={quote}");
            if let Some(start) = tag.find(&needle) {
                let from = start + needle.len();
                let end = tag[from..].find(quote)? + from;
                return Some(Escape::unescape(&tag[from..end]));
            }
        }
        None
    }
}
