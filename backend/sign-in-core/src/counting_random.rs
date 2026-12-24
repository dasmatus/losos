//! Random bytes for the tests here: a count, so no two draws are the same.

use crate::crypto::{NoRandom, Random};
use core::cell::Cell;

/// Hands out 0, 1, 2 and so on.
#[derive(Debug, Default)]
pub(crate) struct CountingRandom(Cell<u8>);

impl Random for CountingRandom {
    fn fill(&self, bytes: &mut [u8]) -> Result<(), NoRandom> {
        for byte in bytes {
            *byte = self.0.get();
            self.0.set(byte.wrapping_add(1));
        }
        Ok(())
    }
}

/// A random source that has nothing to give.
#[derive(Debug, Default)]
pub(crate) struct EmptyRandom;

impl Random for EmptyRandom {
    fn fill(&self, _bytes: &mut [u8]) -> Result<(), NoRandom> {
        Err(NoRandom)
    }
}
