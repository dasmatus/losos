//! What a box says about its accounts in a heartbeat.

use serde::{Deserialize, Serialize};

/// Sent only to an edge whose last answer said it serves sign-in.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, losos_fields::Fields)]
#[fields(get, build)]
pub struct Report {
    /// The box's name on the local network, without `.local`.
    lan: String,
    /// Its accounts, each as [`super::Digest::account`].
    people: Vec<String>,
}

/// Sizes that keep a report well inside a heartbeat's 16 KiB.
#[derive(Debug, Clone, Copy)]
pub(super) enum Size {
    /// Accounts in one report.
    People = 300,
    /// Characters of one digest.
    Digest = 32,
    /// Characters of a DNS label.
    Label = 63,
}

impl Report {
    /// Whether an edge may keep it: `lan` becomes part of an address people
    /// are sent to, so it must be one plain DNS label.
    #[must_use]
    pub fn is_sound(&self) -> bool {
        Self::is_label(&self.lan)
            && self.people.len() <= Size::People as usize
            && self.people.iter().all(|digest| {
                digest.len() == Size::Digest as usize
                    && digest.bytes().all(|byte| byte.is_ascii_hexdigit())
            })
    }

    fn is_label(text: &str) -> bool {
        !text.is_empty()
            && text.len() <= Size::Label as usize
            && !text.starts_with('-')
            && !text.ends_with('-')
            && text
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    }
}
