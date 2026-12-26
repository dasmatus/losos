//! What a unified kernel image leaves in PCR 11: systemd-stub measures the
//! image's own sections before it starts the kernel, in a fixed order, and a
//! gateway never enables the boot phase measurements that would follow.

use sha2::{Digest, Sha256};

use super::pe::{PeError, PeImage};
use super::tpm::Pcr;

/// A unified kernel image, as built.
#[derive(Clone, Copy)]
pub struct UnifiedKernel<'a>(pub &'a [u8]);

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
        let image = PeImage(self.0);
        if image.sections()?.iter().any(|s| s.name == ".profile") {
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
        Ok(pcr.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gateway::pe::tests::tiny_pe;

    #[test]
    fn what_is_not_an_image_has_no_pcr_11() {
        let mut pe = alloc::vec![0u8; 0x200];
        pe[..2].copy_from_slice(b"MZ");
        assert!(UnifiedKernel(&pe).pcr11().is_err());
    }

    #[test]
    fn a_section_is_measured_as_its_name_and_then_its_contents() {
        let expected = Pcr::default()
            .extend(&Sha256::digest(b".linux\0"))
            .extend(&Sha256::digest(b"kernel"));
        assert_eq!(UnifiedKernel(&tiny_pe(b"kernel")).pcr11(), Ok(expected.0));
    }

    /// Compared with `systemd-measure calculate` on a ukify-built image by
    /// the swtpm vector script; set `GW_UKI` and `GW_PCR11` to rerun.
    #[test]
    #[ignore = "needs a unified kernel image and systemd-measure's answer"]
    fn matches_systemd_measure() {
        let uki = std::fs::read(std::env::var("GW_UKI").unwrap()).unwrap();
        let expected = std::env::var("GW_PCR11").unwrap();
        assert_eq!(
            hex::encode(UnifiedKernel(&uki).pcr11().unwrap()),
            expected.to_lowercase()
        );
    }
}
