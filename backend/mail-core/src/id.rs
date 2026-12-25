//! Ids the page sends back, checked before they reach a request.

use crate::Refused;

/// A JMAP id as Stalwart makes them: short, letters and digits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Id<'page>(&'page str);

impl<'page> Id<'page> {
    /// # Errors
    /// When `id` is anything the server would not have made.
    pub fn check(id: &'page str) -> Result<Id<'page>, Refused> {
        if !id.is_empty()
            && id.len() <= 255
            && id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            Ok(Id(id))
        } else {
            Err(Refused::no_message(400))
        }
    }

    #[must_use]
    pub fn as_str(self) -> &'page str {
        self.0
    }
}
