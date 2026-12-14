//! The byte encoding of objects, and their ids.

use super::*;
use crate::error::{Error, Result};
use crate::hash::ObjectId;
use alloc::vec::Vec;

impl Object {
    pub fn kind(&self) -> &'static str {
        match self {
            Object::Chunk(_) => "chunk",
            Object::Blob(_) => "blob",
            Object::Tree(_) => "tree",
            Object::Commit(_) => "commit",
        }
    }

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
                put_u32(out, chunks.len() as u32);
                for c in chunks {
                    out.extend_from_slice(&c.0);
                }
            }
            Object::Tree(entries) => {
                out.push(b'T');
                put_u32(out, entries.len() as u32);
                for e in entries {
                    put_u32(out, e.mode);
                    put_u32(out, e.name.len() as u32);
                    out.extend_from_slice(e.name.as_bytes());
                    out.extend_from_slice(&e.id.0);
                }
            }
            Object::Commit(c) => {
                out.push(b'M');
                out.extend_from_slice(&c.tree.0);
                put_u32(out, c.parents.len() as u32);
                for p in &c.parents {
                    out.extend_from_slice(&p.0);
                }
                out.extend_from_slice(&c.time.to_be_bytes());
                put_len_str(out, &c.author);
                put_len_str(out, &c.message);
            }
        }
    }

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
                    let mode = cur.u32()?;
                    let name = cur.string()?;
                    let mut raw = [0u8; 32];
                    raw.copy_from_slice(cur.take(32)?);
                    entries.push(TreeEntry {
                        name,
                        mode,
                        id: ObjectId(raw),
                    });
                }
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

    pub fn id(&self) -> ObjectId {
        // Chunks are the hot path (every chunk of every file): hash
        // tag+bytes in place instead of building the encoded buffer
        // just to hash it.
        if let Object::Chunk(bytes) = self {
            let mut hasher = blake3::Hasher::new();
            hasher.update(b"C");
            hasher.update(bytes);
            return ObjectId(*hasher.finalize().as_bytes());
        }
        ObjectId::from_bytes(&self.encode())
    }
}

pub(crate) fn put_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_be_bytes());
}

pub(crate) fn put_len_str(out: &mut Vec<u8>, s: &str) {
    put_u32(out, s.len() as u32);
    out.extend_from_slice(s.as_bytes());
}
