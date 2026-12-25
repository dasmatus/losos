//! Reading an object back from its stored bytes.

use super::{Commit, Cursor, EntryNames, Mode, Object, Tag, TreeEntry};
use crate::error::{Error, Result};
use crate::hash::ObjectId;
use alloc::vec::Vec;

impl Object {
    /// Decodes an object from its stored bytes.
    /// # Errors
    /// Fails on bytes that are not an encoded object.
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        let (tag, rest) = bytes.split_first().ok_or(Error::Corrupt("empty object"))?;
        let mut cur = Cursor::new(rest, 0);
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
                        id: ObjectId::new(raw),
                    });
                }
                entries.check_entry_names()?;
                Object::Tree(entries)
            }
            b'M' => {
                let mut raw = [0u8; 32];
                raw.copy_from_slice(cur.take(32)?);
                let tree = ObjectId::new(raw);
                let n = cur.u32()? as usize;
                let mut parents = Vec::with_capacity(n);
                for _ in 0..n {
                    let mut p = [0u8; 32];
                    p.copy_from_slice(cur.take(32)?);
                    parents.push(ObjectId::new(p));
                }
                let time = i64::from_be_bytes(
                    cur.take(8)?
                        .try_into()
                        .map_err(|_| Error::Corrupt("bad commit time"))?,
                );
                let author = cur.string()?;
                let message = cur.string()?;
                let git = cur.rest_field()?;
                Object::Commit(Commit {
                    tree,
                    parents,
                    message,
                    author,
                    time,
                    git,
                })
            }
            b'A' => {
                let target = cur.take_id()?;
                let raw = rest[cur.pos()..].to_vec();
                cur.set_pos(rest.len());
                Object::Tag(Tag::new(target, raw))
            }
            _ => return Err(Error::Corrupt("unknown object tag")),
        };
        if cur.pos() != rest.len() && !matches!(obj, Object::Chunk(_)) {
            return Err(Error::Corrupt("trailing bytes in object"));
        }
        Ok(obj)
    }
}
