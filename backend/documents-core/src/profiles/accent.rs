//! The colours a person can pick for themselves.

use serde::{Deserialize, Serialize};

/// The colours a person can pick, each a pair of tokens in
/// `admin-ui/app/src/styles/tokens.css` (`--person-<name>` and
/// `--person-<name>-wash`) with a light and a dark value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Accent {
    Teal,
    Blue,
    Violet,
    Rose,
    Amber,
    Green,
}

/// What a request does to the colour a person picked.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AccentChange {
    /// It said nothing of it.
    #[default]
    Keep,
    /// Back to the colour of the name.
    OfTheName,
    Chosen(Accent),
}

impl Accent {
    #[must_use]
    pub fn all() -> [Accent; 6] {
        [
            Accent::Teal,
            Accent::Blue,
            Accent::Violet,
            Accent::Rose,
            Accent::Amber,
            Accent::Green,
        ]
    }

    #[must_use]
    pub fn parse(said: &str) -> Option<Accent> {
        Accent::all()
            .into_iter()
            .find(|accent| accent.as_str() == said)
    }

    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Accent::Teal => "teal",
            Accent::Blue => "blue",
            Accent::Violet => "violet",
            Accent::Rose => "rose",
            Accent::Amber => "amber",
            Accent::Green => "green",
        }
    }

    /// The colour of someone who has not picked one: the same for the same
    /// name on every page, so two people side by side usually differ.
    #[must_use]
    pub fn of_name(name: &str) -> Accent {
        // FNV-1a: stable across builds, unlike the standard library's hasher.
        let hash = name.bytes().fold(0x811c_9dc5_u32, |hash, byte| {
            (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)
        });
        let all = Accent::all();
        all[hash as usize % all.len()]
    }
}
