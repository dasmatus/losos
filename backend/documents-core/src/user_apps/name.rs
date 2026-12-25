//! The names that become part of a file's name or a data document.

use super::Limit;

/// A name a request carried, to be checked.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(names(value), new)]
pub struct Name<'a>(&'a str);

impl Name<'_> {
    /// An app's id as the box makes them: `u` and digits.
    #[must_use]
    pub fn is_app_id(&self) -> bool {
        self.0.len() <= 20
            && self.0.strip_prefix('u').is_some_and(|digits| {
                !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit())
            })
    }

    /// A collection or value name: letters, digits, `-` and `_`.
    #[must_use]
    pub fn is_key(&self) -> bool {
        !self.0.is_empty()
            && self.0.chars().count() <= Limit::KeyChars.size()
            && self
                .0
                .chars()
                .all(|letter| letter.is_ascii_alphanumeric() || letter == '-' || letter == '_')
    }
}
