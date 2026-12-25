//! Who may read a repository, as a call asks for it.

use crate::access::Refusal;
use crate::records::Visibility;
use alloc::format;

/// The visibility a call names, in either of its two fields.
pub(super) struct AskedVisibility;

impl AskedVisibility {
    /// `visibility` (`private`, `internal` or `public`), or the `private`
    /// flag alone.
    ///
    /// # Errors
    /// 422 for another word, and for both when they disagree.
    pub(super) fn read(
        visibility: Option<&str>,
        private: Option<bool>,
    ) -> Result<Option<Visibility>, Refusal> {
        let named = match visibility {
            None => None,
            Some(word) => Some(Visibility::parse(word.trim()).ok_or_else(|| {
                Refusal::bad(format!(
                    "\"{word}\" is not a visibility: private, internal or public."
                ))
            })?),
        };
        match (named, private) {
            (Some(named), Some(private)) if private != (named != Visibility::Public) => {
                Err(Refusal::bad(format!(
                    "A {} repository cannot have private set to {private}.",
                    named.as_str()
                )))
            }
            (Some(named), _) => Ok(Some(named)),
            (None, private) => Ok(private.map(Visibility::from_private)),
        }
    }
}

#[cfg(test)]
mod tests;
