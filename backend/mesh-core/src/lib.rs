//! What LosOS boxes sign for each other: the mesh's shared configuration
//! ([`Seal`], [`MeshKey`]) and what one home box says about its people
//! ([`vouched`]). Pure: the caller reads the keys and the clock and talks to
//! the hivemind service that carries the folder ([`folder`]).
#![no_std]

extern crate alloc;

mod digest;
mod fault;
pub mod folder;
mod held;
mod key;
mod seal;
mod signed;
pub mod vouched;

#[cfg(test)]
mod tests;

pub use fault::Fault;
pub use folder::MeshCopy;
pub use held::Held;
pub use key::{MeshKey, NotAKey};
pub use seal::Seal;
pub use signed::Signed;
