use alloc::{collections::BTreeMap, vec::Vec};

use crate::chunk::Chunking;
use crate::error::{Error, Result};
use crate::hash::ObjectId;
use crate::object::{Commit, Object, TreeEntry};
use crate::payload::{BlobChunks, ChunkBytes, Payload};

/// An object read without a chunk's bytes: walks only need to know a
/// chunk is a leaf, and reading every chunk just to drop it was the
/// largest IO waste of push, pull and verify planning.
pub enum Shallow {
    Chunk,
    Full(Object),
}

/// Where objects live: the CLI's is the filesystem, tests use
/// [`MemoryStore`]. `has` is apart from `get` so a sync plan can ask
/// about thousands of ids without decoding any.
pub trait Store {
    /// The object stored under `id`, or `None`.
    /// # Errors
    /// Fails when the store cannot read or decode the object.
    fn get(&mut self, id: &ObjectId) -> Result<Option<Object>>;
    /// [`Shallow::Chunk`] for chunk objects (payload not read where
    /// the store can avoid it), [`Shallow::Full`] otherwise.
    /// # Errors
    /// Fails when the store cannot read or write an object.
    fn get_shallow(&mut self, id: &ObjectId) -> Result<Option<Shallow>> {
        Ok(match self.get(id)? {
            Some(Object::Chunk(_)) => Some(Shallow::Chunk),
            Some(other) => Some(Shallow::Full(other)),
            None => None,
        })
    }
    /// Whether an object is stored under `id`.
    /// # Errors
    /// Fails when the store cannot be read.
    fn has(&mut self, id: &ObjectId) -> Result<bool>;
    /// Store `object`, returning its id. Storing what is already
    /// there is a no-op — dedup is enforced by the address, not by
    /// the caller remembering what it wrote.
    /// # Errors
    /// Fails when the store cannot read or write an object.
    fn put(&mut self, object: &Object) -> Result<ObjectId>;
    /// Stores `object` under the id the caller already computed, which must
    /// equal `object.id()`; the default hashes again through `put`.
    /// # Errors
    /// Fails when the store cannot write the object.
    fn put_known(&mut self, _id: ObjectId, object: &Object) -> Result<ObjectId> {
        self.put(object)
    }
    /// Stores one chunk from borrowed bytes, checking its id first so known
    /// content costs a probe, not a copy and a hash.
    /// # Errors
    /// Fails when the store cannot write the chunk.
    fn put_chunk(&mut self, bytes: &[u8]) -> Result<ObjectId> {
        let id = bytes.chunk_id();
        if self.has(&id)? {
            return Ok(id);
        }
        self.put_known(id, &Object::Chunk(bytes.to_vec()))
    }
}

#[derive(Debug, Default)]
pub struct MemoryStore {
    map: BTreeMap<ObjectId, Object>,
}

impl MemoryStore {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl Store for MemoryStore {
    fn get(&mut self, id: &ObjectId) -> Result<Option<Object>> {
        Ok(self.map.get(id).cloned())
    }

    fn has(&mut self, id: &ObjectId) -> Result<bool> {
        Ok(self.map.contains_key(id))
    }

    fn put(&mut self, object: &Object) -> Result<ObjectId> {
        let id = object.id();
        self.map.entry(id).or_insert_with(|| object.clone());
        Ok(id)
    }
}

/// The typed reads, chunking writes and blob assembly every store
/// gets for free.
pub trait Objects: Store {
    /// The object `id` names, or [`Error::Missing`].
    /// # Errors
    /// Fails when the store cannot read or write an object.
    fn object(&mut self, id: &ObjectId) -> Result<Object> {
        self.get(id)?.ok_or(Error::Missing(*id))
    }

    /// The object `id` names as payload `T`, or [`Error::WrongKind`].
    /// # Errors
    /// Fails when the store cannot read or write an object.
    fn read<T: Payload>(&mut self, id: &ObjectId) -> Result<T> {
        let object = self.object(id)?;
        let got = object.kind();
        T::from_object(object).ok_or(Error::WrongKind {
            want: T::kind(),
            got,
        })
    }

    /// The chunk ids of a blob.
    /// # Errors
    /// Fails when the blob is missing or not a blob.
    fn blob_chunks(&mut self, blob: &ObjectId) -> Result<Vec<ObjectId>> {
        self.read::<BlobChunks>(blob).map(BlobChunks::into_chunks)
    }

    /// The entries of a tree.
    /// # Errors
    /// Fails when the tree is missing or not a tree.
    fn tree_entries(&mut self, tree: &ObjectId) -> Result<Vec<TreeEntry>> {
        self.read(tree)
    }

    /// The snapshot stored under `id`.
    /// # Errors
    /// Fails when it is missing or not a snapshot.
    fn commit_of(&mut self, id: &ObjectId) -> Result<Commit> {
        self.read(id)
    }

    /// Chunk `data` into the store and return the blob over those
    /// chunks, borrowing slices of `data` throughout.
    /// # Errors
    /// Fails when the store cannot read or write an object.
    fn blob_from_data(&mut self, data: &[u8]) -> Result<ObjectId> {
        let mut ids = Vec::new();
        for (a, b) in data.chunk_bounds() {
            ids.push(self.put_chunk(&data[a..b])?);
        }
        self.put(&Object::Blob(ids))
    }

    /// Store chunks whose ids are known, and the blob over them.
    /// # Errors
    /// Fails when the store cannot read or write an object.
    fn blob_from_chunks(&mut self, chunks: &[(ObjectId, Vec<u8>)]) -> Result<ObjectId> {
        let mut ids = Vec::with_capacity(chunks.len());
        for (id, bytes) in chunks {
            ids.push(self.put_known(*id, &Object::Chunk(bytes.clone()))?);
        }
        self.put(&Object::Blob(ids))
    }

    /// Reassemble a blob's bytes. Only as large as the blob itself;
    /// merges call this for contested files, never whole trees.
    /// # Errors
    /// Fails when the store cannot read or write an object.
    fn blob_bytes(&mut self, blob: &ObjectId) -> Result<Vec<u8>> {
        let mut out = Vec::new();
        for c in &self.blob_chunks(blob)? {
            out.extend_from_slice(self.read::<ChunkBytes>(c)?.bytes());
        }
        Ok(out)
    }
}

impl<S: Store + ?Sized> Objects for S {}
