//! The three kinds of object: a chunk of file bytes, a file as its list
//! of chunks, and a folder as its entries.

use alloc::string::String;
use alloc::vec::Vec;

use crate::clock::VersionVector;
use crate::codec::{Reader, Writer};
use crate::error::Error;
use crate::id::ObjectId;

/// The first byte of every encoded object.
#[derive(Debug, Clone, Copy)]
#[repr(u8)]
enum Tag {
    Chunk = 1,
    File = 2,
    Tree = 3,
}

/// What a folder entry names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    File = 1,
    Dir = 2,
}

/// One name in a folder. A deleted entry stays as a tombstone, so a box
/// that missed the delete learns of it instead of bringing the file back.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(
    get(name, size, clock, writer, deleted),
    copy(kind, id),
    set(name, kind, id, size, deleted),
    edit(clock),
    with(name, id, clock),
    take(name),
    build
)]
pub struct Entry {
    name: String,
    kind: Kind,
    id: ObjectId,
    size: u64,
    clock: VersionVector,
    /// The box that made this version, named in a conflict copy.
    writer: u64,
    deleted: bool,
}

/// A decoded object.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Object {
    Chunk(Vec<u8>),
    File { size: u64, chunks: Vec<ObjectId> },
    Tree(Vec<Entry>),
}

impl Object {
    /// The ids this object points at, in order.
    #[must_use]
    pub fn children(&self) -> Vec<ObjectId> {
        match self {
            Self::Chunk(_) => Vec::new(),
            Self::File { chunks, .. } => chunks.clone(),
            Self::Tree(entries) => entries
                .iter()
                .filter(|e| !e.deleted)
                .map(|e| e.id)
                .collect(),
        }
    }

    /// The one encoding of this object.
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut w = Writer::default();
        match self {
            Self::Chunk(bytes) => {
                w.byte(Tag::Chunk as u8);
                w.value_mut().extend_from_slice(bytes);
            }
            Self::File { size, chunks } => {
                w.byte(Tag::File as u8);
                w.number(*size);
                w.number(chunks.len() as u64);
                for c in chunks {
                    w.id(c);
                }
            }
            Self::Tree(entries) => {
                w.byte(Tag::Tree as u8);
                w.number(entries.len() as u64);
                for e in entries {
                    e.encode_into(&mut w);
                }
            }
        }
        w.into_value()
    }

    /// # Errors
    /// [`Error::Malformed`] when `bytes` is not one whole object.
    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
        let mut r = Reader::new(bytes);
        let object = match r.byte()? {
            t if t == Tag::Chunk as u8 => return Ok(Self::Chunk(r.value().to_vec())),
            t if t == Tag::File as u8 => {
                let size = r.number()?;
                let n = r.number()?;
                let chunks = (0..n).map(|_| r.id()).collect::<Result<_, _>>()?;
                Self::File { size, chunks }
            }
            t if t == Tag::Tree as u8 => {
                let n = r.number()?;
                Self::Tree(
                    (0..n)
                        .map(|_| Entry::decode_from(&mut r))
                        .collect::<Result<_, _>>()?,
                )
            }
            _ => return Err(Error::Malformed),
        };
        r.end()?;
        Ok(object)
    }
}

impl Entry {
    fn encode_into(&self, w: &mut Writer) {
        w.bytes(self.name.as_bytes());
        w.byte(self.kind as u8);
        w.id(&self.id);
        w.number(self.size);
        w.clock(&self.clock);
        w.number(self.writer);
        w.byte(u8::from(self.deleted));
    }

    fn decode_from(r: &mut Reader<'_>) -> Result<Self, Error> {
        let name = String::from_utf8(r.bytes()?.to_vec()).map_err(|_| Error::Malformed)?;
        let kind = match r.byte()? {
            k if k == Kind::File as u8 => Kind::File,
            k if k == Kind::Dir as u8 => Kind::Dir,
            _ => return Err(Error::Malformed),
        };
        Ok(Self {
            name,
            kind,
            id: r.id()?,
            size: r.number()?,
            clock: r.clock()?,
            writer: r.number()?,
            deleted: r.byte()? != 0,
        })
    }
}
