//! What a unified kernel image leaves in PCR 11.
//!
//! systemd-stub measures the image's own sections before it starts the
//! kernel: for each section it knows, in a fixed order, one extend with the
//! SHA-256 of the section's name (with its terminating NUL) and one with the
//! SHA-256 of its contents. `.pcrsig` is left out, since it carries the
//! signature over the result. The gateway image never enables the boot
//! phase measurements (`systemd-pcrphase`), so this is the value a running
//! gateway's PCR 11 holds, and the one a box expects.

use losos_access_core::gateway::{pe::PeError, uki::UnifiedKernel};

/// The sections systemd-stub measures, in the order it measures them.
pub const MEASURED: [&str; 14] = UnifiedKernel::measured();

/// PCR 11 after systemd-stub measured `uki` ([`UnifiedKernel::pcr11`]).
///
/// # Errors
/// Why the image does not read.
pub fn pcr11(uki: &[u8]) -> Result<[u8; 32], PeError> {
    UnifiedKernel::new(uki).pcr11()
}
