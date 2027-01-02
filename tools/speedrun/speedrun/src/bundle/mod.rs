//! `speedrun bundle`: the files of one tree as a single file.
//!
//! It is a pack whose first object is the tree. A read-only medium keeps it
//! instead of a store: a compressed image reads one big file in order, and
//! a store's small ones all over the image.

mod create;
mod extract;
mod store;

use std::path::PathBuf;

use clap::Subcommand;

use crate::error::Result;
use crate::repo::Repo;

#[derive(Subcommand)]
pub(crate) enum BundleCmd {
    /// Write every file in DIR to FILE, outside DIR. The same files always
    /// make the same bundle.
    Create { dir: PathBuf, file: PathBuf },
    /// Write a bundle's files into DIR, which must be empty or missing. No
    /// repository is made there.
    Extract { file: PathBuf, dir: PathBuf },
}

impl BundleCmd {
    pub(crate) fn run(self) -> Result<()> {
        match self {
            BundleCmd::Create { dir, file } => BundleCmd::create(&dir, &file),
            BundleCmd::Extract { file, dir } => Repo::unbundle(&file, &dir),
        }
    }
}
