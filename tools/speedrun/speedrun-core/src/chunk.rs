use alloc::vec::Vec;

use crate::error::{Error, Result};
use crate::hash::ObjectId;
use crate::smallvec::InlineVec;

/// Chunk sizes in bytes. A one-line edit usually resyncs within a
/// chunk or two, and a 100 MiB file's chunk table stays in the tens
/// of thousands of ids.
#[derive(Clone, Copy)]
pub enum ChunkSize {
    Min = 1024,
    Max = 16384,
}

impl ChunkSize {
    #[must_use]
    pub const fn bytes(self) -> usize {
        self as usize
    }
}

/// The gear rolling hash: a cut when its low 12 bits are zero
/// (about every 4 KiB past the minimum), forced at the maximum.
#[derive(Default)]
struct Roll {
    hash: u64,
}

impl Roll {
    /// The gear table: one fixed, well-mixed value per byte (splitmix64),
    /// identical on every platform with no runtime seed.
    const fn gear_table() -> [u64; 256] {
        let mut table = [0u64; 256];
        let mut state = 0x243f_6a88_85a3_08d3_u64;
        let mut i = 0;
        while i < 256 {
            state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            table[i] = z ^ (z >> 31);
            i += 1;
        }
        table
    }

    /// Take `byte`, the `len`th of the chunk; true when it ends one.
    fn cut(&mut self, byte: u8, len: usize) -> bool {
        // Built at compile time and kept in read-only memory, like a table.
        let gear: &'static [u64; 256] = const { &Roll::gear_table() };
        self.hash = (self.hash << 1).wrapping_add(gear[usize::from(byte)]);
        let end = len >= ChunkSize::Max.bytes()
            || (len >= ChunkSize::Min.bytes() && self.hash.trailing_zeros() >= 12);
        if end {
            self.hash = 0;
        }
        end
    }
}

/// Content-defined chunking of a byte slice.
pub trait Chunking {
    /// Cut points: a boundary depends only on recent bytes, so an
    /// insertion moves boundaries only until the hash resyncs.
    fn chunk_bounds(&self) -> Vec<(usize, usize)>;
    /// The id of these bytes as one chunk: BLAKE3 of tag and bytes.
    fn chunk_id(&self) -> ObjectId;
    /// Each chunk's id and bytes; empty input has no chunks.
    fn chunk_data(&self) -> Vec<(ObjectId, Vec<u8>)>;
}

impl Chunking for [u8] {
    fn chunk_bounds(&self) -> Vec<(usize, usize)> {
        let mut bounds = Vec::new();
        let mut roll = Roll::default();
        let mut start = 0usize;
        for (i, &b) in self.iter().enumerate() {
            if roll.cut(b, i + 1 - start) {
                bounds.push((start, i + 1));
                start = i + 1;
            }
        }
        if start < self.len() {
            bounds.push((start, self.len()));
        }
        bounds
    }

    fn chunk_id(&self) -> ObjectId {
        let mut hasher = blake3::Hasher::new();
        hasher.update(b"C");
        hasher.update(self);
        ObjectId::new(*hasher.finalize().as_bytes())
    }

    fn chunk_data(&self) -> Vec<(ObjectId, Vec<u8>)> {
        // One contiguous tag+bytes buffer, hashed in one shot, beats
        // two streaming updates; the ids are the same either way.
        let mut scratch: Vec<u8> = Vec::with_capacity(ChunkSize::Max.bytes() + 1);
        self.chunk_bounds()
            .into_iter()
            .map(|(a, b)| {
                scratch.clear();
                scratch.push(b'C');
                scratch.extend_from_slice(&self[a..b]);
                (ObjectId::from_bytes(&scratch), self[a..b].to_vec())
            })
            .collect()
    }
}

/// Streaming chunker: feed slices, get ids at each cut, bit-identical
/// to chunking the whole input, in one fixed buffer of the maximum
/// chunk size whatever the input's size.
#[derive(Default)]
pub struct Chunker {
    buf: InlineVec<u8, { ChunkSize::Max.bytes() }>,
    roll: Roll,
}

impl Chunker {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Feeds bytes in and stores each chunk that is cut.
    /// # Errors
    /// Fails when `f` fails to store a chunk.
    pub fn feed(
        &mut self,
        data: &[u8],
        mut f: impl FnMut(&[u8]) -> Result<ObjectId>,
    ) -> Result<Vec<ObjectId>> {
        let mut ids = Vec::new();
        for &b in data {
            // Cannot overflow: the cut fires at the maximum first.
            self.buf
                .push(b)
                .map_err(|_| Error::Corrupt("chunker exceeded the maximum chunk"))?;
            if self.roll.cut(b, self.buf.len()) {
                ids.push(f(&self.buf)?);
                self.buf.clear();
            }
        }
        Ok(ids)
    }

    /// Stores the last, partial chunk.
    /// # Errors
    /// Fails when `f` fails to store a chunk.
    pub fn finish(
        &mut self,
        mut f: impl FnMut(&[u8]) -> Result<ObjectId>,
    ) -> Result<Vec<ObjectId>> {
        if self.buf.is_empty() {
            return Ok(Vec::new());
        }
        let id = f(&self.buf)?;
        self.buf.clear();
        self.roll = Roll::default();
        Ok(alloc::vec![id])
    }
}
