//! The byte encoding of objects, and their ids.

use super::Object;
use crate::chunk::Chunking;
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
            Object::Tag(_) => "tag",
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
                    out.extend_from_slice(&c.bytes());
                }
            }
            Object::Tree(entries) => {
                out.push(b'T');
                out.put_len(entries.len());
                for e in entries {
                    out.put_u32(e.mode.bits());
                    out.put_len(e.name.len());
                    out.extend_from_slice(e.name.as_bytes());
                    out.extend_from_slice(&e.id.bytes());
                }
            }
            Object::Commit(c) => {
                out.push(b'M');
                out.extend_from_slice(&c.tree.bytes());
                out.put_len(c.parents.len());
                for p in &c.parents {
                    out.extend_from_slice(&p.bytes());
                }
                out.extend_from_slice(&c.time.to_be_bytes());
                out.put_str(&c.author);
                out.put_str(&c.message);
                if let Some(git) = &c.git {
                    out.put_len(git.len());
                    out.extend_from_slice(git);
                }
            }
            Object::Tag(t) => {
                out.push(b'A');
                out.extend_from_slice(&t.target().bytes());
                out.extend_from_slice(t.raw());
            }
        }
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
                let git = c.git.as_ref().map_or(0, |g| 4 + g.len());
                1 + 32
                    + 4
                    + 32 * c.parents.len()
                    + 8
                    + 4
                    + c.author.len()
                    + 4
                    + c.message.len()
                    + git
            }
            Object::Tag(t) => 1 + 32 + t.raw().len(),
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
