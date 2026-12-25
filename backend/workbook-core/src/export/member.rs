//! One member of an exported file's ZIP.

use alloc::string::{String, ToString};

/// A member's name and text, and whether the ZIP may compress it.
pub struct Member {
    pub name: String,
    pub contents: String,
    pub stored: bool,
}

impl Member {
    /// A member kept as it is, so its bytes can be read without unpacking.
    #[must_use]
    pub fn stored(name: &str, contents: String) -> Self {
        Self {
            name: name.to_string(),
            contents,
            stored: true,
        }
    }

    /// A member the ZIP compresses.
    #[must_use]
    pub fn packed(name: &str, contents: String) -> Self {
        Self {
            name: name.to_string(),
            contents,
            stored: false,
        }
    }
}
