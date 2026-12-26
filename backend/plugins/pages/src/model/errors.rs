//! What the page routes refuse.

use alloc::string::String;

/// A request the rules turn down, with the sentence the editor shows.
#[derive(Debug)]
pub struct Invalid(pub String);

impl core::fmt::Display for Invalid {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.0)
    }
}

impl core::error::Error for Invalid {}

/// No such page in `blocks.json`.
#[derive(Debug)]
pub struct NoSuchPage(pub String);

impl core::fmt::Display for NoSuchPage {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "there is no page {}", self.0)
    }
}

impl core::error::Error for NoSuchPage {}

/// Who saved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Author {
    /// The sign-in name, or `spare-key`.
    pub login: String,
    pub name: String,
}
