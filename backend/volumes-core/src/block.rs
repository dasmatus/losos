//! A volume's blocks and the versions a copy moves through.

use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

/// The size of one block and of the batches they travel in, in bytes.
#[derive(Debug, Clone, Copy)]
#[repr(usize)]
pub enum Size {
    Block = 4096,
    /// The most unflushed data a writer holds before it commits by itself.
    Batch = 4 * 1024 * 1024,
}

/// Where a copy stands: the writer's epoch, then its commits counted.
/// Every commit has a version of its own, so equal versions are equal data.
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    losos_fields::Fields,
)]
#[fields(names(number), get, new)]
pub struct Version(i64);

impl Version {
    /// The version before the first commit of `epoch`.
    #[must_use]
    pub fn start_of(epoch: u32) -> Self {
        Self(i64::from(epoch) << 32)
    }

    /// The version after this one, for a writer holding `epoch`.
    #[must_use]
    pub fn next(self, epoch: u32) -> Self {
        Self(self.0.max(Self::start_of(epoch).0) + 1)
    }
}

/// One block of a volume, stamped with the commit that wrote it. A block
/// with no data reads as zeros.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(index, data), copy(stamp), take(data), build)]
pub struct Block {
    index: u64,
    stamp: Version,
    data: Vec<u8>,
}

impl Block {
    /// A block to commit; one of only zeros is kept without its data.
    #[must_use]
    pub fn new(index: u64, stamp: Version, data: Vec<u8>) -> Self {
        let empty = data.iter().all(|byte| *byte == 0);
        Self {
            index,
            stamp,
            data: if empty { Vec::new() } else { data },
        }
    }
}

#[cfg(test)]
mod tests;
