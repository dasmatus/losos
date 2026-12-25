//! The spare key, which opens the log also while lososd is down.

use alloc::borrow::ToOwned;
use alloc::string::String;

/// The box's spare key, as the credential file holds it.
#[derive(Clone, PartialEq, Eq)]
pub struct SpareKey(String);

impl SpareKey {
    /// The key in `file`. An empty file holds none, and opens nothing.
    #[must_use]
    pub fn read(file: &str) -> Option<Self> {
        let key = file.trim();
        (!key.is_empty()).then(|| Self(key.to_owned()))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether `given` is this key. A wrong key takes as long to refuse
    /// whichever of its characters is wrong.
    #[must_use]
    pub fn opens(&self, given: &str) -> bool {
        let (given, kept) = (given.trim().as_bytes(), self.0.as_bytes());
        given.len() == kept.len()
            && given
                .iter()
                .zip(kept)
                .fold(0u8, |differs, (one, other)| differs | (one ^ other))
                == 0
    }

    /// The key an `Authorization` header carries, if it carries one.
    #[must_use]
    pub fn bearer(authorization: &str) -> Option<&str> {
        authorization
            .split_once(' ')
            .filter(|(scheme, _)| scheme.eq_ignore_ascii_case("bearer"))
            .map(|(_, key)| key)
    }
}

#[cfg(test)]
mod tests;
