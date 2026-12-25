//! The names a Compose file gives its services and volumes.

/// One of the file's names.
pub(super) struct Name;

impl Name {
    pub(super) fn is_service(name: &str) -> bool {
        name.len() <= 63
            && name.starts_with(|first: char| first.is_ascii_alphanumeric())
            && name
                .chars()
                .all(|letter| letter.is_ascii_alphanumeric() || matches!(letter, '_' | '.' | '-'))
    }

    /// A named volume becomes a folder, so its name must be one.
    pub(super) fn is_volume(name: &str) -> bool {
        Self::is_service(name) && !name.contains("..")
    }
}
