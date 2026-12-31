//! Which firmware the installed box boots with: `--bios` or `--uefi` wins,
//! then the medium's preset, then the firmware that started this medium.
//! Nobody is asked.

use super::{log_only, FirmwareArgs};
use losos_ctl::installer_io::booted_in_bios;
use losos_installer_core::firmware::Firmware;

impl FirmwareArgs {
    /// The firmware to install for. `medium` says this runs from the
    /// installer medium, whose preset (`LOSOS_FIRMWARE`) counts.
    pub(super) fn decide(&self, medium: bool) -> Result<Firmware, String> {
        let flag = match (self.bios, self.uefi) {
            (true, _) => Some(Firmware::Bios),
            (_, true) => Some(Firmware::Uefi),
            _ => None,
        };
        let preset = std::env::var("LOSOS_FIRMWARE").ok().filter(|_| medium);
        let booted = if booted_in_bios() {
            Firmware::Bios
        } else {
            Firmware::Uefi
        };
        let (firmware, why) = Firmware::decide(flag, preset.as_deref(), booted)?;
        if medium {
            log_only(&firmware.log_line(why));
        }
        Ok(firmware)
    }
}
