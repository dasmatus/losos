//! The short names of assistants, skills and MCP servers.

use alloc::format;
use alloc::string::String;

/// A name to check, and the words a refusal calls it by.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub struct Slug<'a> {
    name: &'a str,
    what: &'a str,
}

impl Slug<'_> {
    /// Lowercase letters, digits and `-`, at most 48, with no `-` at either
    /// end.
    /// # Errors
    /// What the name has to be.
    pub fn check(&self) -> Result<(), String> {
        let allowed = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
        let good = !self.name.is_empty()
            && self.name.len() <= 48
            && self.name.bytes().all(allowed)
            && !self.name.starts_with('-')
            && !self.name.ends_with('-');
        if good {
            Ok(())
        } else {
            Err(format!("{} is letters, digits and -", self.what))
        }
    }
}
