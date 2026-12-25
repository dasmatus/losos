//! Reading a file that an agent may have written.

use std::fs::File;
use std::io::Read as _;
use std::path::Path;

use rustix::fs::{open, Mode, OFlags};

/// An ordinary file of a size git's own files have.
pub(crate) struct Plain;

/// The most bytes that are read.
#[repr(u64)]
enum Most {
    Bytes = 268_435_456,
}

impl Plain {
    /// Its bytes. Nothing for a symlink, a pipe or a device, some of which
    /// never end, and nothing for what is too long.
    pub(crate) fn read(path: &Path) -> Option<Vec<u8>> {
        let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
        let file = File::from(open(path, flags, Mode::empty()).ok()?);
        let about = file.metadata().ok()?;
        if !about.is_file() || about.len() > Most::Bytes as u64 {
            return None;
        }
        let mut bytes = Vec::new();
        file.take(Most::Bytes as u64).read_to_end(&mut bytes).ok()?;
        Some(bytes)
    }

    /// Its text.
    pub(crate) fn text(path: &Path) -> Option<String> {
        String::from_utf8(Self::read(path)?).ok()
    }
}
