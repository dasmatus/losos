//! Whether the disks an install would take hold anything.

use std::fs::File;
use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::Path;

use anyhow::Context as _;
use losos_install_core::{Drives, Lsblk};
use losos_installer_core::blank::Blank;

use crate::installer::MIN_BYTES;

/// The disks of this PC.
pub struct Disks;

impl Disks {
    /// Whether any disk the installer would erase holds something.
    ///
    /// # Errors
    /// There is no such disk, or one cannot be read.
    pub fn used(named: Option<Vec<String>>) -> anyhow::Result<bool> {
        let wanted = match named {
            Some(drives) => Drives::Named(drives),
            None => Drives::Detect {
                min_bytes: MIN_BYTES,
            },
        };
        let lsblk = Lsblk {
            blockdevices: crate::installer_io::read_block_devices()?,
        };
        let drives = wanted
            .resolve(&lsblk)
            .map_err(|refusal| anyhow::Error::msg(refusal.to_string()))?;
        for drive in drives {
            if !Self::is_blank(Path::new(&drive))? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Whether the start and the end of `drive` hold nothing.
    pub(super) fn is_blank(drive: &Path) -> anyhow::Result<bool> {
        let read = || -> std::io::Result<bool> {
            let mut disk = File::open(drive)?;
            let size = disk.seek(SeekFrom::End(0))?;
            for from in [0, Blank::tail(size)] {
                disk.seek(SeekFrom::Start(from))?;
                let mut bytes = Vec::new();
                (&disk).take(Blank::Edge as u64).read_to_end(&mut bytes)?;
                if !Blank::is(&bytes) {
                    return Ok(false);
                }
            }
            Ok(true)
        };
        read().with_context(|| format!("reading {}", drive.display()))
    }
}
