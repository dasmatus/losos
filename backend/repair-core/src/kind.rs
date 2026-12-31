//! The two kinds of service a repair can reach, and what each lets it
//! change.

use losos_fields::Fields;

/// Where a service's settings live.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// An app: its own Compose file.
    App,
    /// A Store service: the values of its record, shown as a Compose file
    /// with one service.
    Store,
}

/// What a repair of one service may write.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Fields)]
#[fields(get)]
pub(crate) struct Reach {
    image_tag: bool,
    volumes: bool,
    healthcheck: bool,
}

impl Kind {
    /// The word in the box's file and on the pages.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::App => "app",
            Self::Store => "service",
        }
    }

    #[must_use]
    pub fn named(word: &str) -> Option<Self> {
        [Self::App, Self::Store]
            .into_iter()
            .find(|kind| kind.as_str() == word)
    }

    /// Settings, the command and the port can change in both. The rest of a
    /// Store service comes from the Store.
    pub(crate) fn reach(self) -> Reach {
        let own_file = self == Self::App;
        Reach {
            image_tag: own_file,
            volumes: own_file,
            healthcheck: own_file,
        }
    }
}
