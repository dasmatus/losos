//! The box's NBD devices, and which of them is free.

use std::path::{Path, PathBuf};

use anyhow::Context as _;
use rustix::fs::{Mode, OFlags};

use crate::device::Device;

impl Device {
    pub(crate) fn all() -> std::io::Result<Vec<PathBuf>> {
        let mut found = Vec::new();
        for entry in std::fs::read_dir("/sys/block")? {
            let path = entry?.path();
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            if name.starts_with("nbd") {
                found.push(path.clone());
            }
        }
        found.sort();
        Ok(found)
    }

    pub(crate) fn node_of(sys: &Path) -> PathBuf {
        Path::new("/dev").join(sys.file_name().unwrap_or_default())
    }

    /// A device with no disk behind it and no filesystem on it.
    ///
    /// # Errors
    /// All are taken.
    pub(crate) fn spare() -> anyhow::Result<PathBuf> {
        let unused = Self::all()?.into_iter();
        let unused = unused.filter(|sys| !sys.join("pid").exists());
        let mut nodes = unused.map(|sys| Self::node_of(&sys));
        let free = nodes.find(|node| Self::let_go_of(node));
        free.context("no NBD device is free")
    }

    /// Whether no filesystem holds the device. One whose disk was taken
    /// away lives on while a process is in it, and would read and write
    /// the next volume's disk as its own.
    fn let_go_of(node: &Path) -> bool {
        let alone = OFlags::RDONLY | OFlags::EXCL | OFlags::CLOEXEC;
        rustix::fs::open(node, alone, Mode::empty()).is_ok()
    }
}
