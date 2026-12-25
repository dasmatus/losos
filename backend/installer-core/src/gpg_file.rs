//! A file of GPG keys on its way into the box, and the words for one that
//! cannot be seeded. A box seeded with a key that never works has no other
//! way to get one, so a bad file stops the install before any disk is touched.

use crate::target_file::GpgKey;
use alloc::format;
use alloc::string::String;
use core::fmt::Display;

/// The file, by the name it is reported under.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(names(value), new)]
pub struct GpgFile<Name>(Name);

impl<Name: Display> GpgFile<Name> {
    /// The words for a file that cannot be read.
    #[must_use]
    pub fn unreadable(&self, cause: impl Display) -> String {
        format!("reading the GPG key {}: {cause}", self.0)
    }

    /// The words for a file whose key is refused.
    #[must_use]
    pub fn refused(&self, why: impl Display) -> String {
        format!("the GPG key {} cannot be seeded: {why}", self.0)
    }

    /// The key to seed from the file's text, `None` for a blank file.
    ///
    /// # Errors
    /// The text is not armour that can go into the target file.
    pub fn key<'text>(&self, text: &'text str) -> Result<Option<&'text str>, String> {
        let key = text.trim();
        if key.is_empty() {
            return Ok(None);
        }
        GpgKey::fault(text).map_or(Ok(Some(key)), |why| Err(self.refused(why)))
    }

    /// The line for a key that will be seeded.
    #[must_use]
    pub fn seeding(fingerprint: impl Display, user_id: Option<&str>) -> String {
        format!(
            "losos-install: seeding GPG key {fingerprint} ({}) for terminal access",
            user_id.unwrap_or("no user id")
        )
    }
}

#[cfg(test)]
mod tests;
