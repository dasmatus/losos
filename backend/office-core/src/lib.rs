//! LosOS Office's rules: kinds of document, their packages and what an import may hold.
#![no_std]

extern crate alloc;
#[cfg(test)]
extern crate std;

pub mod capabilities;
pub mod file_name;
pub mod folder;
pub mod import;
pub mod package;
pub mod picture;
pub mod sources;
