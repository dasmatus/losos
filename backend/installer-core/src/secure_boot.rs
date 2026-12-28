//! What the firmware did about Secure Boot before the medium ran.

/// The firmware's Secure Boot state for this boot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecureBoot {
    /// UEFI, `SecureBoot` = 1: the firmware verified the medium's loader
    /// against its `db` before starting it, so the kernel, initrd and
    /// command line now running are the ones that were signed.
    Enabled,
    /// UEFI, `SecureBoot` = 0 (or no variable): nothing was verified.
    Disabled,
    /// Legacy BIOS: the feature does not exist there.
    Bios,
}

impl SecureBoot {
    /// The EFI variable that says whether the firmware enforced Secure Boot
    /// when it started this medium's loader: four attribute bytes, then one
    /// byte, 1 for enabled.
    #[must_use]
    pub fn variable() -> &'static str {
        "/sys/firmware/efi/efivars/SecureBoot-8be4df61-93ca-11d2-aa0d-00e098032b8c"
    }

    /// Decode the variable's contents as the kernel exposes them in efivarfs.
    #[must_use]
    pub fn from_efivar(bios: bool, var: Option<&[u8]>) -> Self {
        if bios {
            return SecureBoot::Bios;
        }
        match var {
            Some(bytes) if bytes.len() >= 5 && bytes[4] == 1 => SecureBoot::Enabled,
            _ => SecureBoot::Disabled,
        }
    }

    /// The line the installer prints above its firmware menu, so the person
    /// at the screen sees whether the medium they booted was verified.
    #[must_use]
    pub fn banner(self) -> &'static str {
        match self {
            SecureBoot::Enabled => {
                "Secure Boot: enabled. The firmware verified this medium's signature."
            }
            SecureBoot::Disabled => {
                "Secure Boot: disabled. The firmware did not check this medium's signature."
            }
            SecureBoot::Bios => "Secure Boot: not available (legacy BIOS boot).",
        }
    }
}

#[cfg(test)]
mod tests;
