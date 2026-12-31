//! What a box tells the boxes paired with it about its people, so that they
//! can be found there by name.

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use super::Neighbour;

/// A box's people: the name of its chat server, which is the box in every
/// chat address, and who is on it.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Roster {
    server: String,
    people: Vec<Resident>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct Resident {
    name: String,
    #[serde(default)]
    shown: String,
}

/// How much of a roster is said, and believed.
enum Cap {
    /// The most bytes the people of one roster take. The word that carries
    /// it is refused over 64 KiB.
    Bytes = 48 * 1024,
    /// The most characters of a person's own name that are kept.
    Shown = 80,
}

impl Resident {
    /// A sign-in name as a chat address may hold it, and a shown name
    /// without control characters.
    fn checked(name: &str, shown: &str) -> Option<Self> {
        let fits = !name.is_empty()
            && name.len() <= 64
            && name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "._=-".contains(c));
        let shown: String = shown
            .chars()
            .filter(|c| !c.is_control())
            .take(Cap::Shown as usize)
            .collect();
        fits.then(|| Self {
            name: name.into(),
            shown: shown.trim().into(),
        })
    }

    /// What this person takes in a roster, about.
    fn bytes(&self) -> usize {
        self.name.len() + self.shown.len() * 2 + 32
    }
}

impl Roster {
    /// The people of the box whose chat server is `server`. With no chat
    /// server nobody of this box can sign in anywhere else, and the roster
    /// is empty.
    #[must_use]
    pub fn of(server: Option<&str>, people: &[Neighbour]) -> Self {
        let Some(server) = server else {
            return Self::default();
        };
        let mut left = Cap::Bytes as usize;
        Self {
            server: server.to_string(),
            people: people
                .iter()
                .filter_map(|one| Resident::checked(one.name(), one.display_name()))
                .take_while(|one| {
                    let room = left.checked_sub(one.bytes());
                    left = room.unwrap_or(0);
                    room.is_some()
                })
                .collect(),
        }
    }

    /// The roster as it is said.
    #[must_use]
    pub fn word(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// The people of every roster in `words`, as a picker on the box `own`
    /// offers them. A box speaks for its own people alone, so a word about
    /// `own`, or one about a box already heard, counts for nothing.
    #[must_use]
    pub fn heard<'a>(
        own: Option<&str>,
        words: impl IntoIterator<Item = &'a str>,
    ) -> Vec<Neighbour> {
        let mut boxes = BTreeSet::new();
        let mut people = Vec::new();
        for word in words {
            let Ok(roster) = serde_json::from_str::<Self>(word) else {
                continue;
            };
            let server = roster.server.to_ascii_lowercase();
            if !Self::is_host(&server) || own == Some(&server) || !boxes.insert(server.clone()) {
                continue;
            }
            people.extend(roster.residents(&server));
        }
        people
    }

    fn residents<'a>(&'a self, server: &'a str) -> impl Iterator<Item = Neighbour> + 'a {
        let mut names = BTreeSet::new();
        self.people
            .iter()
            .filter_map(|one| Resident::checked(&one.name, &one.shown))
            .filter(move |one| names.insert(one.name.clone()))
            .map(move |one| {
                Neighbour::build()
                    .matrix_id(Some(format!("@{}:{server}", one.name)))
                    .account(Some(format!("{}@{server}", one.name)))
                    .box_name(Some(server.to_string()))
                    .name(one.name)
                    .display_name(one.shown)
                    .email(None)
                    .picture(None)
                    .done()
            })
    }

    /// Whether `server` is a host name, with no port.
    fn is_host(server: &str) -> bool {
        server.len() <= 180
            && server.split('.').all(|label| {
                !label.is_empty()
                    && label.len() <= 63
                    && !label.starts_with('-')
                    && !label.ends_with('-')
                    && label
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            })
    }
}
