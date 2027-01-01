//! A finished system the medium carries: it goes onto the disks as it is,
//! with no clone, no build and no network. The edge gateway's medium has one
//! (nix/edge-installer/), a box's medium has none.

use crate::target_file::Firmware;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// The folder of systems a medium carries. A system differs by the firmware
/// that starts it and by how its disk opens, so there are four: `uefi-tpm`,
/// `uefi-keyfile`, `bios-tpm` and `bios-keyfile`. Beside them, `layouts`
/// holds the scripts that make the disks, one for each number of disks.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(new)]
pub struct Carried {
    folder: String,
}

impl Carried {
    /// The variable that names the folder on the medium.
    #[must_use]
    pub fn variable() -> &'static str {
        "LOSOS_CARRIED_SYSTEM"
    }

    /// The most disks a medium has a layout for.
    #[must_use]
    pub fn most_disks() -> usize {
        8
    }

    /// The firmware's word in the folder.
    fn word(firmware: Firmware) -> &'static str {
        if firmware == Firmware::Bios {
            "bios"
        } else {
            "uefi"
        }
    }

    /// The system for a PC with this firmware, and a chip that opens its disk.
    #[must_use]
    pub fn system(&self, firmware: Firmware, tpm: bool) -> String {
        let unlock = if tpm { "tpm" } else { "keyfile" };
        format!("{}/{}-{unlock}", self.folder, Self::word(firmware))
    }

    /// The script that erases, formats and mounts `disks` disks.
    ///
    /// # Errors
    /// The medium has no layout for that many.
    pub fn layout(&self, firmware: Firmware, disks: usize) -> Result<String, String> {
        if disks == 0 || disks > Self::most_disks() {
            return Err(format!(
                "this medium installs onto 1 to {} disks, not {disks}; unplug some, or name the ones to use with --drives",
                Self::most_disks()
            ));
        }
        Ok(format!(
            "{}/layouts/{}-{disks}",
            self.folder,
            Self::word(firmware)
        ))
    }

    /// The name a layout knows each of `drives` by, and the drive.
    #[must_use]
    pub fn links(drives: &[String]) -> Vec<(String, String)> {
        drives
            .iter()
            .enumerate()
            .map(|(index, drive)| (format!("/dev/losos-install/drive{index}"), drive.clone()))
            .collect()
    }
}

#[cfg(test)]
mod tests;
