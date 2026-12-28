//! One person's hive on one box: objects in, objects out, files cut into
//! chunks. Holding a `Hive` means holding the person's key, so on a
//! standby one exists only while that person is signed in there.

use alloc::vec::Vec;

use speedrun_core::chunk::Chunking;

use crate::error::Error;
use crate::id::{ObjectId, PersonKey};
use crate::object::Object;
use crate::seal::Seal;
use crate::store::Store;

/// A person's key, a cipher and a store, on the box `me`.
#[derive(Debug, losos_fields::Fields)]
#[fields(get(store, me), edit(store), build)]
pub struct Hive<S, C> {
    key: PersonKey,
    cipher: C,
    store: S,
    /// This box's id in version vectors.
    me: u64,
}

impl<S: Store, C: Seal> Hive<S, C> {
    /// Seal and keep `object`, returning its id.
    ///
    /// # Errors
    /// [`Error::Unsealed`] when the cipher refuses, [`Error::Storage`].
    pub fn put(&mut self, object: &Object) -> Result<ObjectId, Error> {
        let plain = object.encode();
        let id = self.key.id_of(&plain);
        if !self.store.has(&id) {
            let sealed = self.cipher.seal(&self.key.sealing_key(&id), &plain)?;
            self.store.put(id, sealed)?;
        }
        Ok(id)
    }

    /// Open the object `id` and check that it is what the id names.
    ///
    /// # Errors
    /// [`Error::Missing`], [`Error::Unsealed`], [`Error::WrongId`] or
    /// [`Error::Malformed`].
    pub fn get(&self, id: &ObjectId) -> Result<Object, Error> {
        let sealed = self.store.get(id).ok_or(Error::Missing)?;
        self.open(id, &sealed)
    }

    /// Open sealed bytes another box sent for `id`, without keeping them.
    ///
    /// # Errors
    /// As [`Hive::get`], less [`Error::Missing`].
    pub fn open(&self, id: &ObjectId, sealed: &[u8]) -> Result<Object, Error> {
        let plain = self.cipher.open(&self.key.sealing_key(id), sealed)?;
        if self.key.id_of(&plain) != *id {
            return Err(Error::WrongId);
        }
        Object::decode(&plain)
    }

    /// Cut `bytes` into chunks and keep them and the file object.
    ///
    /// # Errors
    /// [`Error::Unsealed`] when the cipher refuses.
    pub fn write_file(&mut self, bytes: &[u8]) -> Result<ObjectId, Error> {
        let mut chunks = Vec::new();
        for (start, end) in bytes.chunk_bounds() {
            chunks.push(self.put(&Object::Chunk(bytes[start..end].to_vec()))?);
        }
        self.put(&Object::File {
            size: bytes.len() as u64,
            chunks,
        })
    }

    /// The bytes of the file object `id`.
    ///
    /// # Errors
    /// As [`Hive::get`], and [`Error::Malformed`] when `id` is no file.
    pub fn read_file(&self, id: &ObjectId) -> Result<Vec<u8>, Error> {
        let Object::File { chunks, .. } = self.get(id)? else {
            return Err(Error::Malformed);
        };
        let mut out = Vec::new();
        for chunk in &chunks {
            let Object::Chunk(bytes) = self.get(chunk)? else {
                return Err(Error::Malformed);
            };
            out.extend_from_slice(&bytes);
        }
        Ok(out)
    }

    /// The id of an empty folder, kept so a new hive has a root.
    ///
    /// # Errors
    /// [`Error::Unsealed`] when the cipher refuses.
    pub fn empty_tree(&mut self) -> Result<ObjectId, Error> {
        self.put(&Object::Tree(Vec::new()))
    }
}
