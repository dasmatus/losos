//! Help while somebody writes YAML for a LosOS box: a Mesh CI workflow, an
//! app's Compose file or a machine's cloud-init. What fits at a place, what
//! a key means and what is wrong. Any other YAML file is only checked for
//! being YAML.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod entry;
mod expression;
mod file;
mod keys;
mod kind;
mod names;
mod reader;
mod schema;
#[cfg(test)]
mod tests;
mod types;

pub use file::YamlFile;
pub use keys::Keys;
pub use kind::Kind;
