use alloc::vec::Vec;

use crate::error::{Error, Result};
use crate::hash::ObjectId;
use crate::smallvec::InlineVec;

/// Average chunk size, and the speedrun sync unit. Small enough that
/// a one-line edit usually resyncs within a chunk or two, large
/// enough that the chunk table of a 100 MiB file stays in the tens
/// of thousands of ids.
pub const MIN_CHUNK: usize = 1024;
pub const MAX_CHUNK: usize = 16384;
const MASK: u64 = (1 << 12) - 1;

const GEAR: [u64; 256] = build_gear();

const fn build_gear() -> [u64; 256] {
    let mut table = [0u64; 256];
    let mut state = 0x243f6a8885a308d3u64;
    let mut i = 0;
    while i < 256 {
        // splitmix64: a fixed, well-mixed constant stream, so the
        // table is identical on every platform with no runtime seed.
        state = state.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        table[i] = z ^ (z >> 31);
        i += 1;
    }
    table
}

/// Split `data` at content-defined boundaries: a cut when the gear
/// rolling hash's low 12 bits are zero (expected every ~4 KiB past
/// the minimum), forced at [`MAX_CHUNK`]. Because a boundary depends
/// only on recent bytes, inserting text shifts boundaries only until
/// the hash resynchronises — typically a few chunks — which is the
/// whole reason a small edit syncs as a few chunks instead of a new
/// copy of the file.
pub fn chunk_bounds(data: &[u8]) -> Vec<(usize, usize)> {
    let mut bounds = Vec::new();
    let mut start = 0usize;
    let mut hash = 0u64;
    for (i, &b) in data.iter().enumerate() {
        hash = (hash << 1).wrapping_add(GEAR[b as usize]);
        let len = i + 1 - start;
        if len >= MAX_CHUNK || (len >= MIN_CHUNK && hash & MASK == 0) {
            bounds.push((start, i + 1));
            start = i + 1;
            hash = 0;
        }
    }
    if start < data.len() {
        bounds.push((start, data.len()));
    }
    bounds
}

/// A chunk's id for borrowed bytes: BLAKE3 of tag+bytes, the same
/// value `chunk_data` computes via its scratch buffer (the test
/// suite asserts they agree, so the two paths cannot drift).
pub fn chunk_id(bytes: &[u8]) -> ObjectId {
    let mut hasher = blake3::Hasher::new();
    hasher.update(b"C");
    hasher.update(bytes);
    ObjectId(*hasher.finalize().as_bytes())
}

/// Chunk `data` fully: each chunk's id and bytes. Empty input yields
/// no chunks; the empty blob is the blob over an empty chunk list.
pub fn chunk_data(data: &[u8]) -> Vec<(ObjectId, Vec<u8>)> {
    // One reused scratch buffer for the tagged hash input: a
    // one-shot BLAKE3 over one contiguous buffer measurably beats
    // two streaming updates and the clone+encode an Object would do
    // (measured; ids are identical either way — hash of tag+bytes).
    let mut scratch: Vec<u8> = Vec::with_capacity(MAX_CHUNK + 1);
    chunk_bounds(data)
        .into_iter()
        .map(|(a, b)| {
            let bytes = data[a..b].to_vec();
            scratch.clear();
            scratch.push(b'C');
            scratch.extend_from_slice(&bytes);
            let id = ObjectId::from_bytes(&scratch);
            (id, bytes)
        })
        .collect()
}

/// Streaming chunker: feed arbitrary slices (e.g. a BufReader's
/// buffers from std code), get chunk ids via the callback at each
/// cut. Boundaries and ids are bit-identical to chunking the whole
/// input at once — same gear state machine, just resumable — while
/// memory stays O(MAX_CHUNK) regardless of input size. This is
/// what lets `cache put` store a 2 GiB artifact file without
/// materialising it twice.
pub struct Chunker {
    // Inline fixed-capacity buffer: a chunk is at most MAX_CHUNK
    // bytes by construction (the cut fires at MAX), so this is the
    // one buffer in the crate with a true compile-time bound — no
    // heap allocation per chunker, no sized-to-input Vec.
    buf: InlineVec<u8, MAX_CHUNK>,
    hash: u64,
}

impl Chunker {
    pub fn new() -> Self {
        Chunker {
            buf: InlineVec::new(),
            hash: 0,
        }
    }

    pub fn feed(
        &mut self,
        data: &[u8],
        mut f: impl FnMut(&[u8]) -> Result<ObjectId>,
    ) -> Result<Vec<ObjectId>> {
        let mut ids = Vec::new();
        for &b in data {
            // Cannot overflow: the cut below fires at MAX_CHUNK,
            // before the next byte is pushed.
            self.buf
                .push(b)
                .map_err(|_| Error::Corrupt("chunker exceeded MAX_CHUNK"))?;
            self.hash = (self.hash << 1).wrapping_add(GEAR[b as usize]);
            let len = self.buf.len();
            if len >= MAX_CHUNK || (len >= MIN_CHUNK && self.hash & MASK == 0) {
                ids.push(f(&self.buf)?);
                self.buf.clear();
                self.hash = 0;
            }
        }
        Ok(ids)
    }

    pub fn finish(
        &mut self,
        mut f: impl FnMut(&[u8]) -> Result<ObjectId>,
    ) -> Result<Vec<ObjectId>> {
        if self.buf.is_empty() {
            return Ok(Vec::new());
        }
        let id = f(&self.buf)?;
        self.buf.clear();
        self.hash = 0;
        Ok(alloc::vec![id])
    }
}

impl Default for Chunker {
    fn default() -> Self {
        Self::new()
    }
}
