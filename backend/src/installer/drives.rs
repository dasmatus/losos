//! Which disks an install erases: the ones it was told, or every fixed one.

use super::{BlockDev, Drives, Lsblk, Options, MIN_BYTES};
use crate::installer_io::read_block_devices;

impl Options {
    /// The explicit drive list, or auto-detection over [`MIN_BYTES`].
    pub(super) fn wanted_drives(&self) -> Drives {
        match &self.drives {
            Some(ds) => Drives::Named(ds.clone()),
            None => Drives::Detect {
                min_bytes: MIN_BYTES,
            },
        }
    }

    /// The drives of this install among `lsblk`'s.
    pub(super) fn drives_among(&self, lsblk: &Lsblk) -> Result<Vec<String>, String> {
        self.wanted_drives()
            .resolve(lsblk)
            .map_err(|r| Self::refusal(&r))
    }

    /// The drives in a report's words.
    #[must_use]
    pub fn drives_label(&self) -> String {
        self.drives
            .as_ref()
            .map_or_else(|| "picked by the installer".to_owned(), |ds| ds.join(", "))
    }

    /// Look for the drives now and keep to them, so the disks a countdown
    /// names are the disks erased after it, whatever is plugged in meanwhile.
    ///
    /// # Errors
    /// The drives cannot be listed, or none can be used.
    pub fn settle_drives(&mut self) -> Result<Vec<String>, String> {
        let devs = match self.drives {
            Some(_) => Vec::new(),
            None => read_block_devices().map_err(|e| format!("{e:#}"))?,
        };
        self.settle_among(devs)
    }

    /// [`Self::settle_drives`], among `devs`.
    pub(super) fn settle_among(&mut self, devs: Vec<BlockDev>) -> Result<Vec<String>, String> {
        let drives = self.drives_among(&Lsblk { blockdevices: devs })?;
        self.drives = Some(drives.clone());
        Ok(drives)
    }
}
