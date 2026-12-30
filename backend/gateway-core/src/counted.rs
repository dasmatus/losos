//! Random bytes for the tests: a count, so no two draws are the same.

use core::cell::Cell;
use losos_people_core::random::{NoRandom, Random};

#[derive(Debug, Default)]
pub(crate) struct Counted(Cell<u8>);

impl Random for Counted {
    fn fill(&self, bytes: &mut [u8]) -> Result<(), NoRandom> {
        for byte in bytes {
            *byte = self.0.get();
            self.0.set(self.0.get().wrapping_add(1));
        }
        Ok(())
    }
}
