//! Narinfo text: the one unsigned line, rewritten; everything signed kept.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

use crate::route::Route;

/// Narinfo parsing as methods, so the rules stay testable without files.
pub struct NarInfo;

impl NarInfo {
    /// The NAR name the single `URL:` line names, or none when the text
    /// does not hold exactly one usable URL line.
    #[must_use]
    pub fn nar_name(text: &str) -> Option<String> {
        let mut found: Option<String> = None;
        for line in text.lines() {
            let Some(url) = line.strip_prefix("URL: ") else {
                continue;
            };
            if found.is_some() {
                return None;
            }
            let basename = url.trim().rsplit('/').next().unwrap_or_default();
            let basename = basename.split(['?', '#']).next().unwrap_or_default();
            if basename.is_empty() {
                return None;
            }
            found = Some(basename.to_string());
        }
        found
    }

    /// The narinfo with its `URL:` rewritten to this cache's layout.
    #[must_use]
    pub fn rewrite(text: &str, hash: &str) -> Option<String> {
        let nar_name = Self::nar_name(text)?;
        if !Route::is_nar_name(&nar_name) {
            return None;
        }
        let rewritten: Vec<String> = text
            .lines()
            .map(|line| {
                if line.starts_with("URL: ") {
                    format!("URL: nar/{hash}/{nar_name}")
                } else {
                    line.to_string()
                }
            })
            .collect();
        let mut output = rewritten.join("\n");
        output.push('\n');
        Some(output)
    }

    /// Whether bytes start a narinfo (`StorePath:` is its first line).
    #[must_use]
    pub fn is_narinfo(bytes: &[u8]) -> bool {
        bytes.starts_with(b"StorePath:")
    }

    /// A layer's staging filename: its title's basename, else its digest
    /// hex. Path pieces never survive: only the last component is kept.
    #[must_use]
    pub fn layer_filename(title: Option<&str>, digest: &str) -> Option<String> {
        if let Some(titled) = title.and_then(|value| value.rsplit('/').next()) {
            if !titled.is_empty() && titled != "." && titled != ".." && !titled.contains('\\') {
                return Some(titled.to_string());
            }
        }
        let hex = digest.rsplit(':').next().unwrap_or_default();
        if !hex.is_empty() && hex.chars().all(|digit| digit.is_ascii_hexdigit()) {
            return Some(hex.to_string());
        }
        None
    }
}
