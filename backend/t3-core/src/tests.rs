//! The rules, each in a file of its own.

mod agent;
mod choice;
mod env;
mod files;
mod frames;
mod input;
mod paths;
mod proof;
mod settle;

use alloc::vec::Vec;

use crate::{FilePath, Kind, Stamp};

/// What the tests are made of.
pub(crate) struct Some;

impl Some {
    pub(crate) fn path(path: &str) -> FilePath {
        FilePath::new(path).expect("a path")
    }

    pub(crate) fn file(size: u64, changed: i64) -> Stamp {
        Stamp::new(0o644, Kind::File { size, changed })
    }

    pub(crate) fn folder() -> Stamp {
        Stamp::new(0o755, Kind::Folder)
    }

    pub(crate) fn link(target: &str) -> Stamp {
        let target = Vec::from(target.as_bytes());
        Stamp::new(0o777, Kind::Link { target })
    }
}
