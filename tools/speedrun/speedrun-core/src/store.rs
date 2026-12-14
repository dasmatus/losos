use alloc::{collections::BTreeMap, vec::Vec};

use crate::error::{Error, Result};
use crate::hash::ObjectId;
use crate::object::Object;

/// Where objects live. The CLI implements this over the filesystem;
/// tests use [`MemoryStore`]. `has` is separate from `get` because a
/// sync plan asks "does the remote already store this chunk?" for
/// thousands of ids and must not decompress or decode each answer.
/// A chunk without its payload: traversals (sync planning,
/// reachability) only need to know a chunk is a leaf, and reading
/// and copying every chunk's bytes just to discard them was the
/// single largest IO waste on push/pull/verify planning.
pub enum Shallow {
    Chunk,
    Full(Object),
}

pub trait Store {
    fn get(&mut self, id: &ObjectId) -> Result<Option<Object>>;
    /// [`Shallow::Chunk`] for chunk objects (payload not read where
    /// the store can avoid it), [`Shallow::Full`] otherwise.
    fn get_shallow(&mut self, id: &ObjectId) -> Result<Option<Shallow>> {
        Ok(match self.get(id)? {
            Some(Object::Chunk(_)) => Some(Shallow::Chunk),
            Some(other) => Some(Shallow::Full(other)),
            None => None,
        })
    }
    fn has(&mut self, id: &ObjectId) -> Result<bool>;
    /// Store `object`, returning its id. Storing what is already
    /// there is a no-op — dedup is enforced by the address, not by
    /// the caller remembering what it wrote.
    fn put(&mut self, object: &Object) -> Result<ObjectId>;
    /// Store `object` whose id the caller already computed (tree
    /// plans and scan workers know theirs; re-hashing on the way in
    /// was pure waste). The default recomputes via `put`; stores
    /// with a fast path override it. The caller guarantees
    /// `id == object.id()`.
    fn put_known(&mut self, _id: ObjectId, object: &Object) -> Result<ObjectId> {
        self.put(object)
    }
    /// Store one chunk from borrowed bytes (the blob-building hot
    /// path): dedup-checked by id first, so re-storing known
    /// content costs a probe, not a copy+hash. Default impl makes
    /// exactly one owned copy (inside the Object); stores with a
    /// direct write path override it.
    fn put_chunk(&mut self, bytes: &[u8]) -> Result<ObjectId> {
        let id = crate::chunk::chunk_id(bytes);
        if self.has(&id)? {
            return Ok(id);
        }
        self.put_known(id, &Object::Chunk(bytes.to_vec()))
    }
}

#[derive(Debug, Default)]
pub struct MemoryStore {
    pub map: BTreeMap<ObjectId, Object>,
}

impl MemoryStore {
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

pub fn get_or_err<S: Store>(store: &mut S, id: &ObjectId) -> Result<Object> {
    store.get(id)?.ok_or(Error::Missing(*id))
}

pub fn put_chunk<S: Store>(store: &mut S, bytes: &[u8]) -> Result<ObjectId> {
    store.put_chunk(bytes)
}

/// Chunk `data` into the store and return the blob over those
/// chunks. Borrows slices of `data` throughout: no per-chunk
/// copies beyond what the store itself keeps.
pub fn blob_from_data<S: Store>(store: &mut S, data: &[u8]) -> Result<ObjectId> {
    let mut ids = Vec::new();
    for (a, b) in crate::chunk::chunk_bounds(data) {
        ids.push(store.put_chunk(&data[a..b])?);
    }
    store.put(&Object::Blob(ids))
}

pub fn blob_from_chunks<S: Store>(
    store: &mut S,
    chunks: &[(ObjectId, Vec<u8>)],
) -> Result<ObjectId> {
    let mut ids = Vec::with_capacity(chunks.len());
    for (id, bytes) in chunks {
        let stored = store.put_known(*id, &Object::Chunk(bytes.clone()))?;
        debug_assert_eq!(stored, *id);
        ids.push(stored);
    }
    store.put(&Object::Blob(ids))
}

/// Reassemble a blob's bytes. Only as large as the blob itself; the
/// merge code calls this for contested files, never for whole trees.
pub fn blob_bytes<S: Store>(store: &mut S, blob: &ObjectId) -> Result<Vec<u8>> {
    match get_or_err(store, blob)? {
        Object::Blob(chunks) => {
            let mut out = Vec::new();
            for c in &chunks {
                match get_or_err(store, c)? {
                    Object::Chunk(bytes) => out.extend_from_slice(&bytes),
                    other => {
                        return Err(Error::WrongKind {
                            want: "chunk",
                            got: other.kind(),
                        })
                    }
                }
            }
            Ok(out)
        }
        other => Err(Error::WrongKind {
            want: "blob",
            got: other.kind(),
        }),
    }
}

pub fn blob_chunks<S: Store>(store: &mut S, blob: &ObjectId) -> Result<Vec<ObjectId>> {
    match get_or_err(store, blob)? {
        Object::Blob(chunks) => Ok(chunks),
        other => Err(Error::WrongKind {
            want: "blob",
            got: other.kind(),
        }),
    }
}

pub fn tree_entries<S: Store>(
    store: &mut S,
    tree: &ObjectId,
) -> Result<Vec<crate::object::TreeEntry>> {
    match get_or_err(store, tree)? {
        Object::Tree(entries) => Ok(entries),
        other => Err(Error::WrongKind {
            want: "tree",
            got: other.kind(),
        }),
    }
}

pub fn commit_of<S: Store>(store: &mut S, id: &ObjectId) -> Result<crate::object::Commit> {
    match get_or_err(store, id)? {
        Object::Commit(c) => Ok(c),
        other => Err(Error::WrongKind {
            want: "commit",
            got: other.kind(),
        }),
    }
}
