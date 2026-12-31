//! The pictures a document names in its `src="..."` attributes.

mod canvas;

pub use canvas::CanvasPictures;

use crate::file_name::FileName;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// Finds, rewrites and names the pictures of one document.
pub struct PictureSources;

impl PictureSources {
    /// A `src="..."` attribute's start, scanned for literally.
    const fn prefix() -> &'static str {
        "src=\""
    }

    /// Whether `value` is a plain relative reference: not empty, not starting
    /// with `/`, no `:` (no URL scheme, no Windows drive), no backslash, and no
    /// `..` path component.
    pub(super) fn plain_relative(value: &str) -> bool {
        !value.is_empty()
            && !value.starts_with('/')
            && !value.contains(':')
            && !value.contains('\\')
            && value.split('/').all(|part| part != "..")
    }

    /// Every `src="<value>"` in `document` that is a plain relative name, in
    /// order of first appearance, duplicates removed. Whether the picture
    /// exists is the caller's question. A single pass, so a value that itself
    /// looks like `src="..."` is not rescanned.
    #[must_use]
    pub fn collect(document: &str) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let mut rest = document;
        while let Some(at) = rest.find(Self::prefix()) {
            let after = &rest[at + Self::prefix().len()..];
            let Some(end) = after.find('"') else { break };
            let value = &after[..end];
            if Self::plain_relative(value) && !out.iter().any(|seen| seen == value) {
                out.push(value.to_string());
            }
            rest = &after[end + 1..];
        }
        out
    }

    /// `document` with every `src="<value>"` whose value is a key of `map`
    /// replaced by `map`'s value. A single pass over `src="..."`, so a rewritten
    /// value is never rewritten again; values not in `map` are left untouched.
    #[must_use]
    pub fn rewrite(document: &str, map: &BTreeMap<String, String>) -> String {
        let mut out = String::with_capacity(document.len());
        let mut rest = document;
        while let Some(at) = rest.find(Self::prefix()) {
            out.push_str(&rest[..at + Self::prefix().len()]);
            let after = &rest[at + Self::prefix().len()..];
            if let Some(end) = after.find('"') {
                let value = &after[..end];
                match map.get(value) {
                    Some(replacement) => out.push_str(replacement),
                    None => out.push_str(value),
                }
                out.push('"');
                rest = &after[end + 1..];
            } else {
                out.push_str(after);
                rest = "";
            }
        }
        out.push_str(rest);
        out
    }

    /// `name`, or `name (2)`, `name (3)`, … until it is not in `used`.
    #[must_use]
    pub fn unique_name(name: &str, used: &BTreeSet<String>) -> String {
        if !used.contains(name) {
            return name.to_string();
        }
        let mut number = 2;
        loop {
            let candidate = FileName::numbered(name, number);
            if !used.contains(&candidate) {
                return candidate;
            }
            number += 1;
        }
    }
}

#[cfg(test)]
mod tests;
