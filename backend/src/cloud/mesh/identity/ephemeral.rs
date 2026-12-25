//! A key for the tests, kept nowhere.

use super::*;

impl Identity {
    /// A key that lives only in memory, for tests.
    pub(crate) fn ephemeral() -> Self {
        let doc = Ed25519KeyPair::generate_pkcs8(&SystemRandom::new()).expect("rng");
        Identity {
            key: Ed25519KeyPair::from_pkcs8(doc.as_ref()).expect("fresh key parses"),
        }
    }
}
