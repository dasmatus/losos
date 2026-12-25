//! Object ids, and the person's key they are derived from.
//!
//! An id is BLAKE3 keyed with a key only the person's session has, so a
//! standby box sees opaque ids and cannot test whether a known file is
//! among them. The same key also derives each object's sealing key.

/// What each derived key is for. Distinct labels keep the two apart.
#[derive(Debug, Clone, Copy)]
enum Purpose {
    Ids,
    Sealing,
}

impl Purpose {
    fn label(self) -> &'static str {
        match self {
            Self::Ids => "losos hivemind 2026-12 object ids",
            Self::Sealing => "losos hivemind 2026-12 sealing keys",
        }
    }
}

/// The id of one object: 32 bytes of keyed BLAKE3 over its plaintext.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, losos_fields::Fields)]
#[fields(names(bytes), copy, new)]
pub struct ObjectId([u8; 32]);

/// A person's master key, made on their home box. Never stored on a
/// standby: it arrives there only for the length of a session.
#[derive(Clone)]
pub struct PersonKey {
    ids: [u8; 32],
    sealing: [u8; 32],
}

impl PersonKey {
    /// Derive the id and sealing keys from the 32-byte master key.
    #[must_use]
    pub fn from_master(master: &[u8; 32]) -> Self {
        Self {
            ids: blake3::derive_key(Purpose::Ids.label(), master),
            sealing: blake3::derive_key(Purpose::Sealing.label(), master),
        }
    }

    /// The id of `plain`, an encoded object.
    #[must_use]
    pub fn id_of(&self, plain: &[u8]) -> ObjectId {
        ObjectId(*blake3::keyed_hash(&self.ids, plain).as_bytes())
    }

    /// The key that seals the object `id`, unique to that content, so a
    /// fixed nonce is safe and sealing twice gives the same bytes.
    #[must_use]
    pub fn sealing_key(&self, id: &ObjectId) -> [u8; 32] {
        *blake3::keyed_hash(&self.sealing, &id.0).as_bytes()
    }
}

impl core::fmt::Debug for PersonKey {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("PersonKey(..)")
    }
}
