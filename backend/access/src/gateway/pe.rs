//! Authenticode hashes of PE images: the digest UEFI firmware measures into
//! PCR 4 for every program it starts. The gateway image's build computes
//! the hashes of its unified kernel image and of the kernel inside it with
//! this, so the box knows in advance which programs may appear in PCR 4.
//!
//! The algorithm is Microsoft's "Windows Authenticode Portable Executable
//! Signature Format", as EDK2's `HashPeImage` implements it: the headers
//! without the checksum and the certificate-table entry, then every section
//! in file order, then whatever follows the sections apart from the
//! certificate table.

use losos_access_core::gateway::pe::PeImage;
pub use losos_access_core::gateway::pe::{PeError, Section};

/// The sections of `pe`, in header order.
///
/// # Errors
/// Why the image does not read.
pub fn sections(pe: &[u8]) -> Result<Vec<Section>, PeError> {
    PeImage::new(pe).sections()
}

/// The contents of the section called `name` ([`PeImage::section`]).
///
/// # Errors
/// Why the image does not read.
pub fn section<'a>(pe: &'a [u8], name: &str) -> Result<Option<&'a [u8]>, PeError> {
    PeImage::new(pe).section(name)
}

/// The Authenticode SHA-256 of `pe`.
///
/// # Errors
/// Why the image does not read.
pub fn authenticode_sha256(pe: &[u8]) -> Result<[u8; 32], PeError> {
    PeImage::new(pe).authenticode_sha256()
}
