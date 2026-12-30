//! `ghcr-cache-core`: the proxy's rules without std. The server crate adds
//! the HTTP server and the HTTP client around these.

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod artifact;
pub mod config;
pub mod counters;
pub mod index;
pub mod manifest;
pub mod narinfo;
pub mod page;
pub mod registry;
pub mod route;

pub use artifact::Artifact;
pub use config::Config;
pub use counters::{Counter, Counters};
pub use index::{Index, Known};
pub use manifest::Manifest;
pub use narinfo::NarInfo;
pub use page::StatsPage;
pub use registry::{Challenge, Repository};
pub use route::Route;
