//! Who is in a call: a person of the room, a guest or an agent.

use alloc::string::String;

use crate::ids::UserId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    /// A person of the room; for a guest, a made-up id under
    /// `guest.invalid` that no homeserver hands out.
    pub user: UserId,
    /// The Matrix device the browser says it is. Unchecked: it only tells
    /// the other members which device to send their media key to, and a
    /// wrong one just gets no key.
    pub device: String,
    /// A guest who came in through a link, with the name they gave.
    pub guest: Option<Guest>,
    /// An agent a person added to the call: it speaks as that person's
    /// user and device, and is not a person of the room itself.
    pub agent: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guest {
    pub name: String,
    /// The invite they came in on: one guest at a time per link.
    pub invite: String,
}

impl Member {
    /// Someone of the room: not a guest, not an agent. A call lasts as long
    /// as one of them is in it.
    #[must_use]
    pub fn is_person(&self) -> bool {
        self.guest.is_none() && !self.agent
    }

    /// Whether `device` could be a Matrix device id: what the homeserver
    /// hands out is short and printable.
    pub(crate) fn device_ok(device: &str) -> bool {
        !device.is_empty()
            && device.len() <= 64
            && device
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"_-.".contains(&byte))
    }
}
