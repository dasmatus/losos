//! Who may read a repository, a wiki or what an assistant knows.

use alloc::format;
use alloc::string::String;
use serde::Serialize;

/// Who may read, past the people it is shared with. One shared vocabulary
/// across LosOS Repos, wikis and LosOS Tag: private, then internal, then
/// public, in that order (`Visibility::rank`). What each value grants
/// differs by feature: a repository's readers, a wiki's readers, or a
/// tag's reader clearance. A tag reads; it is never a publisher.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Visibility {
    /// Private: nothing but the owner and the people it is shared with;
    /// for a tag, the person's own data, their own assistants and
    /// collaborators.
    Private,
    /// Internal: everyone with an account on the box, signed in; for a
    /// tag, anything on the box.
    Internal,
    /// Public: anything the box is allowed to show, over the edge to
    /// people without an account. A tag never reads anonymously; it is a
    /// reader, never a publisher.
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

    /// The order, private = 0, internal = 1, public = 2.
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
        match word {
            "private" => Some(Visibility::Private),
            "internal" => Some(Visibility::Internal),
            "public" => Some(Visibility::Public),
            _ => None,
        }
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

/// A visibility is read from the wire through the same shared parser
/// ([`Visibility::parse`]): exactly `private`, `internal`, `public`;
/// anything else is refused.
impl<'de> serde::Deserialize<'de> for Visibility {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let raw: String = serde::Deserialize::deserialize(deserializer)?;
        Visibility::parse(&raw).ok_or_else(|| {
            serde::de::Error::custom(format!(
                "\"{raw}\" is not a visibility: private, internal or public"
            ))
        })
    }
}
