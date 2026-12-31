//! The firmware the installed box boots with, chosen before anything is
//! erased and without asking anybody.

use alloc::format;
use alloc::string::String;

/// A kind of firmware, and so of boot loader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Firmware {
    /// Legacy BIOS (`--bios`).
    Bios,
    /// UEFI (`--uefi`).
    Uefi,
}

impl Firmware {
    // A typo must not silently install with the default. The firmware that
    // booted the medium is the only one proven to work on the machine.
    /// The firmware to install for, and why: the flag, else the medium's
    /// preset (`auto` or empty leaves it open), else what `booted` it.
    ///
    /// # Errors
    /// The preset is no known word, or UEFI is asked of a BIOS boot.
    pub fn decide(
        flag: Option<Self>,
        preset: Option<&str>,
        booted: Self,
    ) -> Result<(Self, &'static str), String> {
        let preset = match preset.map(str::trim) {
            None | Some("" | "auto") => None,
            Some("bios") => Some(Self::Bios),
            Some("uefi") => Some(Self::Uefi),
            Some(word) => {
                return Err(format!(
                    "LOSOS_FIRMWARE={word}: expected auto, bios or uefi"
                ));
            }
        };
        let choice = match (flag, preset) {
            (Some(flag), _) => (flag, "asked for on the command line"),
            (None, Some(preset)) => (preset, "preset on this medium"),
            (None, None) => (booted, "the firmware that started this medium"),
        };
        if choice.0 == Self::Uefi && booted == Self::Bios {
            return Err("cannot install for UEFI when the installer was booted in BIOS mode; reboot the installer in UEFI mode".into());
        }
        Ok(choice)
    }

    #[must_use]
    pub fn is_bios(self) -> bool {
        self == Self::Bios
    }

    /// The line the install log keeps about the choice.
    #[must_use]
    pub fn log_line(self, why: &str) -> String {
        let name = match self {
            Self::Bios => "BIOS",
            Self::Uefi => "UEFI",
        };
        format!("losos-install: firmware: {name} ({why})")
    }
}

#[cfg(test)]
mod tests;
