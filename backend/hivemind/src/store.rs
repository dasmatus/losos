//! Where sealed objects are kept. lososd keeps them as files with a Turso
//! index; tests and the in-memory planner use [`MemStore`].

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use crate::error::Error;
use crate::id::ObjectId;

/// Sealed bytes by id. A store never sees plaintext.
pub trait Store {
    fn has(&self, id: &ObjectId) -> bool;
    fn get(&self, id: &ObjectId) -> Option<Vec<u8>>;
    /// # Errors
    /// [`Error::Storage`] when the bytes could not be kept.
    fn put(&mut self, id: ObjectId, sealed: Vec<u8>) -> Result<(), Error>;
}

/// A store in memory that also counts what went in, which the tests use
/// to show how little a sync moves.
#[derive(Debug, Default, Clone, losos_fields::Fields)]
#[fields(get)]
pub struct MemStore {
    objects: BTreeMap<ObjectId, Vec<u8>>,
    bytes_in: u64,
}

impl Store for MemStore {
    fn has(&self, id: &ObjectId) -> bool {
        self.objects.contains_key(id)
    }

    fn get(&self, id: &ObjectId) -> Option<Vec<u8>> {
        self.objects.get(id).cloned()
    }

    fn put(&mut self, id: ObjectId, sealed: Vec<u8>) -> Result<(), Error> {
        if !self.objects.contains_key(&id) {
            self.bytes_in = self.bytes_in.saturating_add(sealed.len() as u64);
            self.objects.insert(id, sealed);
        }
        Ok(())
    }
}
