//! Which conversation an operation is about.

use alloc::format;
use alloc::string::String;
use core::fmt;

use crate::Error;

/// Which `SimpleX` conversation a chat operation targets; rendered as
/// `@<id>` for a contact, `#<id>` for a group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatRef {
    /// A one-to-one conversation with a contact.
    Contact(i64),
    /// A group conversation.
    Group(i64),
}

impl ChatRef {
    /// The conversation id, scoped to the person's own profile.
    #[must_use]
    pub fn id(self) -> i64 {
        match self {
            ChatRef::Contact(id) | ChatRef::Group(id) => id,
        }
    }

    /// `"contact"` or `"group"`.
    #[must_use]
    pub fn kind(self) -> &'static str {
        match self {
            ChatRef::Contact(_) => "contact",
            ChatRef::Group(_) => "group",
        }
    }

    /// `@<id>` / `#<id>`, the `SimpleX` command form.
    #[must_use]
    pub fn render(self) -> String {
        match self {
            ChatRef::Contact(id) => format!("@{id}"),
            ChatRef::Group(id) => format!("#{id}"),
        }
    }

    /// Build a [`ChatRef`] from `kind` (`"contact"`|`"group"`) and id.
    ///
    /// # Errors
    /// `kind` is neither.
    pub fn from_kind(kind: &str, id: i64) -> Result<ChatRef, Error> {
        match kind {
            "contact" => Ok(ChatRef::Contact(id)),
            "group" => Ok(ChatRef::Group(id)),
            _ => Err(Error::Invalid(
                "kind must be \"contact\" or \"group\"".into(),
            )),
        }
    }

    /// The same reference, refused when its id is negative.
    pub(crate) fn checked(self) -> Result<ChatRef, Error> {
        if self.id() < 0 {
            return Err(Error::Invalid("chat id must not be negative".into()));
        }
        Ok(self)
    }
}

impl fmt::Display for ChatRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.render())
    }
}
