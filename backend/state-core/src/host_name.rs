//! The box's name on the LAN and on its edge, `losos.hostName`.
//!
//! A new box is called `<adjective>-losos`, the adjective drawn from
//! `host_name/adjectives.txt`. A name an admin sets is kept as typed; a
//! picked name is drawn again only when another box holds it ([`Sighting`]).

use alloc::format;
use alloc::string::{String, ToString};

mod adjectives;
mod pace;
mod rename;
mod settings_file;
mod sighting;
mod verdict;

use adjectives::Adjectives;
pub use rename::Rename;
pub use sighting::Sighting;
pub use verdict::Verdict;

/// A value for `losos.hostName`.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(names(value), get, new)]
pub struct HostName(String);

impl HostName {
    /// The name every box ships with in the tree (`modules/overrides.nix`).
    #[must_use]
    pub fn stock() -> Self {
        Self("losos".to_string())
    }

    /// A fresh `<adjective>-losos`. `draw` is a random number.
    #[must_use]
    pub fn pick(draw: u64) -> Self {
        Self::stock().pick_besides(draw)
    }

    /// A picked name other than this one, so a box that has to give its name
    /// up never draws it again. `draw` is a random number.
    #[must_use]
    pub fn pick_besides(&self, draw: u64) -> Self {
        let others = Adjectives::listed().without(|word| *self == Self::from_word(word));
        Self::from_word(others.drawn(draw).unwrap_or("calm"))
    }

    fn from_word(word: &str) -> Self {
        Self(format!("{word}-{}", Self::stock().0))
    }

    /// Whether this is a name the box drew itself: `<listed adjective>-losos`.
    /// Only such a name is ever drawn again; the stock name and any other
    /// name are left alone.
    #[must_use]
    pub fn is_picked(&self) -> bool {
        let suffix = format!("-{}", Self::stock().0);
        self.0
            .strip_suffix(&suffix)
            .is_some_and(|word| Adjectives::listed().holds(word))
    }
}

#[cfg(test)]
mod tests;
