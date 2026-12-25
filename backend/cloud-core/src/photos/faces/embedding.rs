//! The numbers `SFace` turns a face into. Two faces of one person point the
//! same way.

use alloc::vec::Vec;

/// What is done with a face's 128 numbers.
#[derive(Debug, Clone, Copy)]
pub struct Embedding;

impl Embedding {
    /// Faces whose embeddings' cosine is at least this are one person. Tested
    /// on NASA's portraits of three astronauts: one person's pictures came out
    /// between 0.54 and 0.78, two people's never above 0.44.
    #[must_use]
    pub const fn same_person() -> f32 {
        0.5
    }

    /// The numbers at length one; `sqrt` is the platform's square root.
    #[must_use]
    pub fn normalised(mut numbers: Vec<f32>, sqrt: fn(f32) -> f32) -> Vec<f32> {
        let norm = sqrt(numbers.iter().map(|x| x * x).sum::<f32>());
        if norm > 0.0 {
            for x in &mut numbers {
                *x /= norm;
            }
        }
        numbers
    }

    /// The cosine of two vectors of length one.
    #[must_use]
    pub fn cosine(one: &[f32], other: &[f32]) -> f32 {
        one.iter().zip(other).map(|(x, y)| x * y).sum()
    }

    /// The numbers as the database keeps them.
    #[must_use]
    pub fn to_blob(numbers: &[f32]) -> Vec<u8> {
        numbers.iter().flat_map(|x| x.to_le_bytes()).collect()
    }

    /// The numbers back from [`Self::to_blob`].
    #[must_use]
    pub fn from_blob(blob: &[u8]) -> Vec<f32> {
        blob.as_chunks::<4>()
            .0
            .iter()
            .map(|chunk| f32::from_le_bytes(*chunk))
            .collect()
    }
}
