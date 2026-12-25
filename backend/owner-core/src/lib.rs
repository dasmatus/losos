//! What a box keeps for its owner: schizo mode with its wipe orders, and
//! the receipt of the claim that made the box theirs. The rules only;
//! lososd keeps the files, hashes the codes and reads the clock.
#![no_std]

extern crate alloc;
#[cfg(test)]
extern crate std;

pub mod receipt;
pub mod schizo;

#[cfg(test)]
mod tests;
