//! The byte encoding of objects, and their ids.

use super::{Commit, Cursor, EntryNames, Mode, Object, TreeEntry};
use crate::chunk::Chunking;
use crate::error::{Error, Result};
use crate::hash::ObjectId;
use alloc::vec::Vec;

impl Object {
    #[must_use]
    pub fn kind(&self) -> &'static str {
        match self {
            Object::Chunk(_) => "chunk",
            Object::Blob(_) => "blob",
            Object::Tree(_) => "tree",
            Object::Commit(_) => "commit",
        }
    }

    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.encoded_len());
        self.encode_into(&mut out);
        out
    }

    pub fn encode_into(&self, out: &mut Vec<u8>) {
        match self {
            Object::Chunk(bytes) => {
                out.push(b'C');
                out.extend_from_slice(bytes);
            }
            Object::Blob(chunks) => {
                out.push(b'B');
                out.put_len(chunks.len());
                for c in chunks {
                    out.extend_from_slice(&c.0);
                }
            }
            Object::Tree(entries) => {
                out.push(b'T');
                out.put_len(entries.len());
                for e in entries {
                    out.put_u32(e.mode.bits());
                    out.put_len(e.name.len());
                    out.extend_from_slice(e.name.as_bytes());
                    out.extend_from_slice(&e.id.0);
                }
            }
            Object::Commit(c) => {
                out.push(b'M');
                out.extend_from_slice(&c.tree.0);
                out.put_len(c.parents.len());
                for p in &c.parents {
                    out.extend_from_slice(&p.0);
                }
                out.extend_from_slice(&c.time.to_be_bytes());
                out.put_str(&c.author);
                out.put_str(&c.message);
            }
        }
    }

    /// Decodes an object from its stored bytes.
    /// # Errors
    /// Fails on bytes that are not an encoded object.
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        let (tag, rest) = bytes.split_first().ok_or(Error::Corrupt("empty object"))?;
        let mut cur = Cursor { buf: rest, pos: 0 };
        let obj = match tag {
            b'C' => Object::Chunk(rest.to_vec()),
            b'B' => {
                let n = cur.u32()? as usize;
                let mut chunks = Vec::with_capacity(n);
                for _ in 0..n {
                    chunks.push(cur.take_id()?);
                }
                Object::Blob(chunks)
            }
            b'T' => {
                let n = cur.u32()? as usize;
                let mut entries = Vec::with_capacity(n);
                for _ in 0..n {
                    let mode = Mode::from_bits(cur.u32()?)?;
                    let name = cur.string()?;
                    let mut raw = [0u8; 32];
                    raw.copy_from_slice(cur.take(32)?);
                    entries.push(TreeEntry {
                        name,
                        mode,
                        id: ObjectId(raw),
                    });
                }
                entries.check_entry_names()?;
                Object::Tree(entries)
            }
            b'M' => {
                let mut raw = [0u8; 32];
                raw.copy_from_slice(cur.take(32)?);
                let tree = ObjectId(raw);
                let n = cur.u32()? as usize;
                let mut parents = Vec::with_capacity(n);
                for _ in 0..n {
                    let mut p = [0u8; 32];
                    p.copy_from_slice(cur.take(32)?);
                    parents.push(ObjectId(p));
                }
                let time = i64::from_be_bytes(
                    cur.take(8)?
                        .try_into()
                        .map_err(|_| Error::Corrupt("bad commit time"))?,
                );
                let author = cur.string()?;
                let message = cur.string()?;
                Object::Commit(Commit {
                    tree,
                    parents,
                    message,
                    author,
                    time,
                })
            }
            _ => return Err(Error::Corrupt("unknown object tag")),
        };
        if cur.pos != rest.len() && !matches!(obj, Object::Chunk(_)) {
            return Err(Error::Corrupt("trailing bytes in object"));
        }
        Ok(obj)
    }

    /// Bytes `encode` would produce, computed arithmetically: for
    /// counting transferred/stored bytes without allocating the
    /// encoded buffer just to measure it.
    #[must_use]
    pub fn encoded_len(&self) -> usize {
        match self {
            Object::Chunk(bytes) => 1 + bytes.len(),
            Object::Blob(chunks) => 5 + 32 * chunks.len(),
            Object::Tree(entries) => {
                5 + entries.iter().map(|e| 8 + e.name.len() + 32).sum::<usize>()
            }
            Object::Commit(c) => {
                1 + 32 + 4 + 32 * c.parents.len() + 8 + 4 + c.author.len() + 4 + c.message.len()
            }
        }
    }

    #[must_use]
    pub fn id(&self) -> ObjectId {
        // Chunks are the hot path (every chunk of every file): hash
        // tag+bytes in place instead of building the encoded buffer
        // just to hash it.
        if let Object::Chunk(bytes) = self {
            return bytes.chunk_id();
        }
        ObjectId::from_bytes(&self.encode())
    }
}

/// Big-endian, length-prefixed fields of the encoding.
trait Put {
    fn put_u32(&mut self, v: u32);
    fn put_len(&mut self, n: usize);
    fn put_str(&mut self, s: &str);
}

impl Put for Vec<u8> {
    fn put_u32(&mut self, v: u32) {
        self.extend_from_slice(&v.to_be_bytes());
    }

    /// A count; no object holds 2^32 entries, so the saturation never fires.
    fn put_len(&mut self, n: usize) {
        self.put_u32(u32::try_from(n).unwrap_or(u32::MAX));
    }

    fn put_str(&mut self, s: &str) {
        self.put_len(s.len());
        self.extend_from_slice(s.as_bytes());
    }
}
