//! What the local gateway changed on this box, and which of its admins did
//! it: the newest entries, as the box keeps them.

use alloc::collections::VecDeque;
use alloc::string::{String, ToString};
use serde::{Deserialize, Serialize};

enum Limit {
    Entries = 500,
    NameBytes = 32,
}

/// The gateway's admin behind a call, as the gateway names them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GatewayAdmin(String);

impl GatewayAdmin {
    /// A name the gateway sent. `None` for one that no gateway gives out, so
    /// nothing else ends up in the log.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        let plain = |byte: u8| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'.' | b'-' | b'_')
        };
        let fits = !name.is_empty() && name.len() <= Limit::NameBytes as usize;
        (fits && name.bytes().all(plain)).then(|| Self(name.to_string()))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// What was changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum What {
    /// An option, with its Nix literal, or `None` for the default.
    Option { name: String, value: Option<String> },
    /// Something in the apps, by the route the gateway called.
    Call { route: String, outcome: String },
}

/// One entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(new)]
pub struct Change {
    /// Seconds since 1970.
    at: u64,
    /// The gateway's address.
    gateway: String,
    /// `None` when the gateway did not say.
    by: Option<GatewayAdmin>,
    #[serde(flatten)]
    what: What,
}

/// The log, oldest entry first.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Changes {
    #[serde(default)]
    changes: VecDeque<Change>,
}

impl Changes {
    /// Add `new`, and drop the oldest entries there is no room for.
    pub fn add(&mut self, new: impl IntoIterator<Item = Change>) {
        self.changes.extend(new);
        let over = self.changes.len().saturating_sub(Limit::Entries as usize);
        self.changes.drain(..over);
    }

    /// The entries as the page lists them, newest first.
    pub fn newest(&self) -> impl Iterator<Item = &Change> {
        self.changes.iter().rev()
    }
}

#[cfg(test)]
mod tests;
