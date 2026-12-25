//! What the installer medium says about itself.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;

/// The medium's own settings.
pub struct Medium;

impl Medium {
    /// The GitHub App's client ID from its credential's text; none when it
    /// is empty.
    #[must_use]
    pub fn client_id(credential: &str) -> Option<String> {
        let id = credential.trim();
        (!id.is_empty()).then(|| id.to_owned())
    }

    /// `os_release` with the medium's `release` stamped in, as the box's
    /// own is.
    #[must_use]
    pub fn os_release(os_release: String, release: Option<&str>) -> String {
        match release {
            Some(release) if !release.is_empty() => {
                format!("IMAGE_VERSION={release}\n{os_release}")
            }
            _ => os_release,
        }
    }
}

#[cfg(test)]
mod tests;
