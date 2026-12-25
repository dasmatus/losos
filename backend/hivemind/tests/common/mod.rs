//! A home box and a standby with one person's key, in memory.

use losos_hivemind::aes::Aes256Gcm;
use losos_hivemind::{Hive, MemStore, PersonKey};

pub(crate) type TestHive = Hive<MemStore, Aes256Gcm>;

pub(crate) struct Boxes;

impl Boxes {
    pub(crate) fn hive(me: u64) -> TestHive {
        Hive::build()
            .key(PersonKey::from_master(&[7u8; 32]))
            .cipher(Aes256Gcm)
            .store(MemStore::default())
            .me(me)
            .done()
    }
}
