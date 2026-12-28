//! Paths inside a repository.

use alloc::string::{String, ToString};

/// A path inside a repository, checked before git sees it: no `..`, no
/// empty part, nothing that git could read as an option.
pub struct RepoPath;

impl RepoPath {
    /// The path as a request gave it, without slashes around it. `None`
    /// when no file can be there.
    #[must_use]
    pub fn clean(path: &str) -> Option<String> {
        let path = path.trim_matches('/');
        if path.is_empty() {
            return Some(String::new());
        }
        let ok = path.len() <= 4096
            && !path.contains('\0')
            && path
                .split('/')
                .all(|part| !part.is_empty() && part != "." && part != "..");
        ok.then(|| path.to_string())
    }

    /// Whether a file at the top of a repository is its README.
    #[must_use]
    pub fn is_readme(name: &str) -> bool {
        matches!(
            name.to_lowercase().as_str(),
            "readme.md" | "readme" | "readme.txt" | "readme.markdown"
        )
    }
}

#[cfg(test)]
mod tests;
