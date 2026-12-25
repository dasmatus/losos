//! The cursors in a room. An entry (a cursor and a name) belongs to the
//! peer that first sent it, so one peer cannot move or remove another's.

use super::PeerId;
use alloc::collections::BTreeMap;
use alloc::sync::Arc;
use alloc::vec::Vec;

/// One client's entry, as the awareness protocol carries it.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(parts, new)]
pub struct Cursor {
    clock: u32,
    /// `null` for a client that left.
    json: Arc<str>,
}

/// Everyone's entries, by Yjs client id, with the peer each belongs to.
#[derive(Debug, Default)]
pub struct Presence {
    entries: BTreeMap<u64, (PeerId, Cursor)>,
}

impl Presence {
    /// Whether nobody has a cursor.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Every client's entry, for a newcomer.
    pub fn all(&self) -> impl Iterator<Item = (u64, Cursor)> + '_ {
        self.entries
            .iter()
            .map(|(client, (_, cursor))| (*client, cursor.clone()))
    }

    /// Take `client`'s entry from `peer`; false when it is another peer's
    /// or no news, and is not to be passed on.
    pub fn take(&mut self, peer: PeerId, client: u64, cursor: &Cursor) -> bool {
        match self.entries.get(&client) {
            Some((owner, _)) if *owner != peer => return false,
            Some((_, known)) if known.clock >= cursor.clock => return false,
            _ => {}
        }
        if &*cursor.json == "null" {
            self.entries.remove(&client);
        } else {
            self.entries.insert(client, (peer, cursor.clone()));
        }
        true
    }

    /// Clear the entries of a peer that left; what the others are to be
    /// told about each.
    pub fn leave(&mut self, peer: PeerId) -> Vec<(u64, Cursor)> {
        let gone: Vec<u64> = self
            .entries
            .iter()
            .filter(|(_, (owner, _))| *owner == peer)
            .map(|(client, _)| *client)
            .collect();
        gone.into_iter()
            .filter_map(|client| {
                let (_, cursor) = self.entries.remove(&client)?;
                let left = Cursor {
                    clock: cursor.clock + 1,
                    json: "null".into(),
                };
                Some((client, left))
            })
            .collect()
    }

    /// Forget everyone.
    pub fn clear(&mut self) {
        self.entries.clear();
    }
}
