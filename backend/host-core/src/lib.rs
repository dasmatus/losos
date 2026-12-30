//! The programs lososd runs on the box, without running them: the arguments
//! each gets and how its output is read.
#![no_std]

extern crate alloc;

pub mod curl;
pub mod disk;
pub mod git;
pub mod output;
pub mod tree;
pub mod unit;

#[cfg(test)]
mod tests;
