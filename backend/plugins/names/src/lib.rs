//! The names lososd and its plugins both take, in one place so a rule that
//! changes on one side changes on the other. Each check is a plain yes or
//! no; the caller says what was wrong in its own words.
#![no_std]

extern crate alloc;

/// Longest release name of an installed app: the namespace prefix lososd
/// puts in front of it still has to fit a DNS label.
pub const MAX_RELEASE_CHARS: usize = 40;
/// Longest owner or repository name on LosOS Repos.
pub const MAX_REPO_PART_CHARS: usize = 100;
/// Longest LosOS Cloud path, in bytes.
pub const MAX_PATH_BYTES: usize = 1024;

/// A release name of an app from the Apps search: small letters, digits
/// and dashes, a letter first, no dash last.
#[must_use]
pub fn release(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= MAX_RELEASE_CHARS
        && name.starts_with(|c: char| c.is_ascii_lowercase())
        && !name.ends_with('-')
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Something installed from the store.
#[derive(Debug, Clone, Copy)]
pub struct StoreInstall;

impl StoreInstall {
    /// Whether `id` is one lososd makes for an install.
    #[must_use]
    pub fn is_id(id: &str) -> bool {
        id.strip_prefix("ins-").is_some_and(|rest| {
            rest.len() == 16
                && rest
                    .chars()
                    .all(|c| c.is_ascii_digit() || matches!(c, 'a'..='f'))
        })
    }
}

/// An owner or a repository name on LosOS Repos: letters, digits, `-`, `_`
/// and `.`, never `.` or `..` alone.
#[must_use]
pub fn repo_part(part: &str) -> bool {
    !part.is_empty()
        && part != "."
        && part != ".."
        && part.chars().count() <= MAX_REPO_PART_CHARS
        && part
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

/// A path inside LosOS Cloud: from the top (`/`), no empty, `.` or `..`
/// part, no backslash, nothing that is not printable. `/` itself is one.
#[must_use]
pub fn cloud_path(path: &str) -> bool {
    if !path.starts_with('/') || path.len() > MAX_PATH_BYTES {
        return false;
    }
    if path == "/" {
        return true;
    }
    path.trim_end_matches('/')
        .split('/')
        .skip(1)
        .all(|part| !part.is_empty() && part != "." && part != ".." && !part.contains('\\'))
        && !path.chars().any(char::is_control)
}

#[cfg(test)]
mod tests;
