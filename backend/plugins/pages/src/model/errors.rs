//! What the page routes refuse.

use alloc::string::String;

/// A request the rules turn down, with the sentence the editor shows.
#[derive(Debug, losos_fields::Fields)]
#[fields(names(reason), new)]
pub struct Invalid(String);

impl core::fmt::Display for Invalid {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.0)
    }
}

impl core::error::Error for Invalid {}

/// No such page in `blocks.json`.
#[derive(Debug, losos_fields::Fields)]
#[fields(names(page), new)]
pub struct NoSuchPage(String);

impl core::fmt::Display for NoSuchPage {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "there is no page {}", self.0)
    }
}

impl core::error::Error for NoSuchPage {}

/// Who saved.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, edit(login), new)]
pub struct Author {
    /// The sign-in name, or `spare-key`.
    login: String,
    name: String,
}
