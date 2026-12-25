//! What a unified kernel image leaves in PCR 11: systemd-stub measures the
//! image's own sections before it starts the kernel, in a fixed order, and a
//! gateway never enables the boot phase measurements that would follow.

use sha2::{Digest, Sha256};

use super::pe::{PeError, PeImage};
use super::tpm::Pcr;

/// A unified kernel image, as built.
#[derive(Clone, Copy, losos_fields::Fields)]
#[fields(names(value), new)]
pub struct UnifiedKernel<'a>(&'a [u8]);

impl UnifiedKernel<'_> {
    /// The sections systemd-stub measures, in the order it measures them
    /// (systemd's `unified_sections`). `.pcrsig` is left out, since it
    /// carries the signature over the result.
    #[must_use]
    pub const fn measured() -> [&'static str; 14] {
        [
            ".linux", ".osrel", ".cmdline", ".initrd", ".ucode", ".splash", ".dtb", ".uname",
            ".sbat", ".pcrpkey", ".profile", ".dtbauto", ".hwids", ".efifw",
        ]
    }

    /// PCR 11 after systemd-stub measured it, from zero. An image with
    /// profiles is refused: the stub would measure one chosen profile.
    ///
    /// # Errors
    /// Why the image does not read.
    pub fn pcr11(self) -> Result<[u8; 32], PeError> {
        let image = PeImage::new(self.0);
        if image.sections()?.iter().any(|s| *s.name() == ".profile") {
            return Err(PeError::Malformed("a unified kernel image with profiles"));
        }
        let mut pcr = Pcr::default();
        for name in Self::measured() {
            if let Some(data) = image.section(name)? {
                // Each section is two extends: its name with the terminating
                // NUL, then its contents.
                let label = Sha256::new().chain_update(name).chain_update([0]);
                pcr = pcr.extend(&label.finalize()).extend(&Sha256::digest(data));
            }
        }
        Ok(pcr.value())
    }
}

#[cfg(test)]
mod tests;
