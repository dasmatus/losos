//! `ghcr-cache-core`: the proxy's rules without std. The server crate adds
//! sockets, files, threads and the registry client around these.

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod config;
pub mod failures;
pub mod narinfo;
pub mod route;

pub use config::Config;
pub use failures::Failures;
pub use narinfo::NarInfo;
pub use route::Route;
