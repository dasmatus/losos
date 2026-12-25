//! The key that sees payments and cannot spend them.

use super::{encode_address, order_index, ViewingKey, REVISION};
use zcash_address::unified;
use zcash_address::unified::Encoding;

impl ViewingKey {
    /// The key as the edge stores it: an incoming viewing key with the
    /// Orchard part alone (`uivk…`), whatever the seller pasted.
    pub(crate) fn encode(&self) -> String {
        unified::Uivk::try_from_items(
            REVISION,
            vec![unified::Uitem::Data(unified::Ivk::Orchard(
                self.ivk.to_bytes(),
            ))],
        )
        .expect("one Orchard item is a valid unified viewing key")
        .encode(&self.network)
    }

    /// The Orchard-only unified address of order number `n`.
    #[must_use]
    pub fn order_address(&self, n: u32) -> String {
        encode_address(&self.ivk.address_at(order_index(n)), self.network)
    }

    /// The wallet's own first address, diversifier index 0, shown back to
    /// the seller so they can tell which wallet the edge pays to.
    pub(crate) fn wallet_address(&self) -> String {
        encode_address(&self.ivk.address_at(0u32), self.network)
    }

    /// Order number `n`'s, if `address` is one of this key's order addresses.
    pub(super) fn order_of(&self, address: &orchard::Address) -> Option<u32> {
        let j = self.ivk.diversifier_index(address)?;
        let bytes = j.as_bytes();
        if bytes[10] != 1 || bytes[4..10].iter().any(|b| *b != 0) {
            return None;
        }
        Some(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }
}
