//! The app API version the box speaks.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// The version the server reports. The apps warn about servers they think
/// too old, so it is a current one; the box speaks the client API of this
/// release.
pub struct Release;

impl Release {
    #[must_use]
    pub const fn numbers() -> [u32; 4] {
        [34, 0, 4, 1]
    }

    #[must_use]
    pub const fn text() -> &'static str {
        "34.0.4"
    }

    /// Every number, with dots.
    #[must_use]
    pub fn dotted() -> String {
        let parts: Vec<String> = Self::numbers().iter().map(ToString::to_string).collect();
        parts.join(".")
    }
}
