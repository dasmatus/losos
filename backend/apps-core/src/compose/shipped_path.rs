//! Paths of the files an app ships.

use alloc::{
    format,
    string::{String, ToString},
};

/// A path as a Compose file names it, relative to the app's folder.
pub(super) struct ShippedPath;

impl ShippedPath {
    /// The path without a leading `./`, or none when it could lead outside
    /// the app's folder.
    pub(super) fn relative(path: &str) -> Option<String> {
        let trimmed = path.trim();
        let trimmed = trimmed.strip_prefix("./").unwrap_or(trimmed);
        let trimmed = trimmed.trim_end_matches('/');
        if trimmed.is_empty() || trimmed == "." {
            return Some(String::new());
        }
        if trimmed.starts_with('/') || trimmed.starts_with('~') || trimmed.contains('\0') {
            return None;
        }
        let inside = trimmed
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..");
        inside.then(|| trimmed.to_string())
    }

    /// `path` is something the app shipped: a file, or a folder above one.
    pub(super) fn is_shipped(path: &str, files: &[String]) -> bool {
        path.is_empty() || files.iter().any(|file| Self::is_at_or_under(file, path))
    }

    /// `file` is `place`, or is in the folder `place`.
    pub(super) fn is_at_or_under(file: &str, place: &str) -> bool {
        place.is_empty() || file == place || file.starts_with(&format!("{place}/"))
    }
}

#[cfg(test)]
mod tests;
