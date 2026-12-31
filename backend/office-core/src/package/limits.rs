//! How large a packed document and each of its members may be.

use super::Kind;
use crate::import::ImportLimits;

/// The caps of a packed document, in bytes unless a count.
pub struct PackageLimits;

impl PackageLimits {
    /// A packed file is at most 64 MiB compressed input.
    #[must_use]
    pub const fn packed() -> usize {
        64 * 1024 * 1024
    }

    /// No packed file may expand past 160 MiB total uncompressed, whatever its
    /// header claims.
    #[must_use]
    pub const fn extract() -> usize {
        160 * 1024 * 1024
    }

    /// The pictures gathered into a new package together: under
    /// [`Self::packed`] even when none of them compresses.
    #[must_use]
    pub const fn gathered() -> u64 {
        48 * 1024 * 1024
    }

    /// `mimetype` + `manifest.json` + the document + 1024 pictures.
    #[must_use]
    pub const fn entries() -> usize {
        1027
    }

    /// Largest picture count: the members without `mimetype`, `manifest.json`
    /// and the document.
    #[must_use]
    pub const fn media_entries() -> usize {
        Self::entries() - 3
    }

    /// The UTF-8 text of a document of `kind`: a diagram is as large as
    /// Diagrams opens, the others are MDX.
    #[must_use]
    pub const fn document(kind: Kind) -> usize {
        match kind {
            Kind::Canvas => 8 * 1024 * 1024,
            Kind::Paper | Kind::Slides | Kind::Template => ImportLimits::mdx(),
        }
    }

    /// Each picture under `media/`.
    #[must_use]
    pub const fn media() -> u64 {
        ImportLimits::media()
    }

    /// The `mimetype` member.
    #[must_use]
    pub const fn mimetype() -> u64 {
        128
    }

    /// The `manifest.json` member: 1 MiB.
    #[must_use]
    pub const fn manifest() -> u64 {
        1024 * 1024
    }
}
