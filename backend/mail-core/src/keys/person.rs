//! A person's name as it appears in the key store's paths.

use alloc::{format, string::String};

use crate::Refused;

/// A name that is safe in a path. The people file's names are already this
/// shape (`crate::people` in lososd), checked again here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Person<'a>(&'a str);

impl<'a> Person<'a> {
    /// # Errors
    /// When `name` could name anything but a folder of its own.
    pub fn named(name: &'a str) -> Result<Person<'a>, Refused> {
        if !name.is_empty()
            && name.len() <= 64
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
            && !name.starts_with('.')
        {
            Ok(Person(name))
        } else {
            Err(Refused::new(400, "no such person"))
        }
    }

    #[must_use]
    pub fn as_str(self) -> &'a str {
        self.0
    }

    /// The credential the person's locked key is sealed as.
    #[must_use]
    pub fn credential(self) -> String {
        format!("mail-key-{}", self.0)
    }
}
