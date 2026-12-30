//! `losos sync`: a folder on this computer kept the same as a person's
//! `LosOS` Cloud files, both ways, over the `WebDAV` the cloud serves.
//!
//! `plan` compares the folder, the box and what both were after the last
//! pass (`base`); `apply` carries its steps out.

mod apply;
pub mod background;
mod base;
#[cfg(windows)]
mod explorer;
pub mod folder;
mod local;
mod names;
mod owner;
mod pass;
mod pause;
mod plan;
mod remote;
pub mod status;
mod tree;
mod watch;
mod xml;

pub use background::Background;
pub use folder::Folder;
pub use pass::{Pass, Report};
pub use status::{Stage, Status};
pub use watch::Watch;

#[cfg(test)]
mod tests;
