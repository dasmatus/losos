//! The text a repository wants a pull request's description to start as.

use alloc::string::String;

/// The file that holds it: `pull_request_template.md`, in any letter case.
pub struct Template;

impl Template {
    /// The folders it may be in, the first one first; "" is the top.
    #[must_use]
    pub fn folders() -> [&'static str; 3] {
        [".github", "", "docs"]
    }

    /// Whether a file of this name is one.
    #[must_use]
    pub fn is_named(name: &str) -> bool {
        name.eq_ignore_ascii_case("pull_request_template.md")
    }

    /// Its text out of the bytes of the file; `None` when it says nothing.
    #[must_use]
    pub fn read(bytes: &[u8]) -> Option<String> {
        let text = String::from_utf8_lossy(bytes).replace("\r\n", "\n");
        (!text.trim().is_empty()).then_some(text)
    }
}
