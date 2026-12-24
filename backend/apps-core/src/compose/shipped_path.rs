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
mod tests {
    use super::ShippedPath;

    #[test]
    fn relative_paths_stay_inside_the_app() {
        let relative = ShippedPath::relative;
        assert_eq!(relative("./site/").as_deref(), Some("site"));
        assert_eq!(relative(".").as_deref(), Some(""));
        assert_eq!(relative("a/b").as_deref(), Some("a/b"));
        assert!(relative("../x").is_none());
        assert!(relative("a/../../x").is_none());
        assert!(relative("/etc").is_none());
        assert!(relative("~/x").is_none());
    }

    #[test]
    fn a_folder_holds_its_own_files_only() {
        let under = ShippedPath::is_at_or_under;
        assert!(under("site/a.html", "site"));
        assert!(under("site", "site"));
        assert!(under("site", ""));
        assert!(!under("site-old/a.html", "site"));
    }
}
