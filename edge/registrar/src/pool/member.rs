//! What a box says of itself to share its storage. Its address is not part
//! of it: the other boxes find the name on their own network.

use serde::{Deserialize, Serialize};

/// A box's name on its network, the port its storage answers on and the
/// public key it answers with, in hex.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[serde(try_from = "Told")]
#[fields(get(name))]
pub struct Member {
    name: String,
    port: u16,
    key: String,
}

/// The same, before it is looked at.
#[derive(Debug, Deserialize)]
struct Told {
    name: String,
    port: u16,
    key: String,
}

/// The lengths a key may have in hex: room for a post-quantum one.
#[derive(Debug, Clone, Copy)]
#[repr(usize)]
enum Key {
    Least = 64,
    Most = 12_288,
}

impl Member {
    /// Whether both cannot be on one list.
    #[must_use]
    pub fn clashes(&self, other: &Self) -> bool {
        self.name == other.name || self.key == other.key
    }

    /// `kitchen.local`, and nothing that leads out of the network.
    fn is_name(name: &str) -> bool {
        name.strip_suffix(".local")
            .is_some_and(crate::relay::dns_label)
    }

    fn is_key(key: &str) -> bool {
        let hex = |byte: u8| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte);
        let lengths = Key::Least as usize..=Key::Most as usize;
        key.len().is_multiple_of(2) && lengths.contains(&key.len()) && key.bytes().all(hex)
    }
}

impl TryFrom<Told> for Member {
    type Error = &'static str;

    fn try_from(told: Told) -> Result<Self, Self::Error> {
        let Told { name, port, key } = told;
        if !Self::is_name(&name) {
            return Err("name must be a box's .local name");
        }
        if port == 0 || !Self::is_key(&key) {
            return Err("port or key is none of a box's");
        }
        Ok(Self { name, port, key })
    }
}
