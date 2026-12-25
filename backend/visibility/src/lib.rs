//! Who may read something, past the people it is shared with. One word
//! across LosOS Repos, wikis and LosOS Tag. What each value grants differs
//! by feature: a repository's readers, a wiki's readers, or a tag's reader
//! clearance.
#![no_std]

extern crate alloc;

use alloc::{format, string::String};

use serde::{Deserialize, Deserializer, Serialize};

/// Private, then internal, then public, in Git's order ([`Visibility::rank`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Visibility {
    /// Nothing but the owner and the people it is shared with; for a tag,
    /// the person's own data, their own assistants and collaborators.
    Private,
    /// Everyone with an account on the box, signed in; for a tag,
    /// anything on the box.
    Internal,
    /// Anything the box is allowed to show, over the edge to people
    /// without an account. A tag never reads anonymously: it is a reader,
    /// never a publisher.
    Public,
}

impl Visibility {
    /// The three, in Git's order, private first.
    #[must_use]
    pub fn all() -> [Visibility; 3] {
        [
            Visibility::Private,
            Visibility::Internal,
            Visibility::Public,
        ]
    }

    /// The order: private 0, internal 1, public 2.
    #[must_use]
    pub fn rank(self) -> u8 {
        match self {
            Visibility::Private => 0,
            Visibility::Internal => 1,
            Visibility::Public => 2,
        }
    }

    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Visibility::Private => "private",
            Visibility::Internal => "internal",
            Visibility::Public => "public",
        }
    }

    /// The shared parser: exactly `private`, `internal`, `public`; any
    /// other value, including old level names, is `None`.
    #[must_use]
    pub fn parse(word: &str) -> Option<Visibility> {
        Visibility::all()
            .into_iter()
            .find(|known| known.as_str() == word)
    }

    /// The `private` flag, for a caller that sends only that.
    #[must_use]
    pub fn from_private(private: bool) -> Visibility {
        if private {
            Visibility::Private
        } else {
            Visibility::Public
        }
    }
}

/// Read from the wire through the same shared parser; anything else is
/// refused.
impl<'de> Deserialize<'de> for Visibility {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw: String = Deserialize::deserialize(deserializer)?;
        Visibility::parse(&raw).ok_or_else(|| {
            serde::de::Error::custom(format!(
                "\"{raw}\" is not a visibility: private, internal or public"
            ))
        })
    }
}

#[cfg(test)]
mod tests;
