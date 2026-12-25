//! Search inside files: what is read, how text comes out of it and how hits are shown.
#![no_std]

extern crate alloc;
#[cfg(test)]
extern crate std;

pub mod grep;
pub mod kind;
pub mod limits;
pub mod markup;
pub mod plain;
pub mod repository;
