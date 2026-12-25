//! The store's document templates, and putting one into a person's files.

pub mod install;

pub use losos_store_core::templates::{
    DavWrite, Entry, Family, NotTaken, Placed, Placing, Template,
};

#[cfg(test)]
mod tests;
