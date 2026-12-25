//! How large an imported package and what comes out of it may be.

/// The caps of an import, in bytes unless a count or a ratio.
pub struct ImportLimits;

impl ImportLimits {
    /// A source package larger than this is refused before it is opened; this
    /// is the compressed source file size.
    #[must_use]
    pub const fn package() -> usize {
        64 * 1024 * 1024
    }

    /// Entries in the ZIP central directory a package may have.
    #[must_use]
    pub const fn entries() -> usize {
        4096
    }

    /// One XML part, uncompressed.
    #[must_use]
    pub const fn part() -> u64 {
        16 * 1024 * 1024
    }

    /// One picture, uncompressed.
    #[must_use]
    pub const fn media() -> u64 {
        32 * 1024 * 1024
    }

    /// All pictures in one package together, uncompressed.
    #[must_use]
    pub const fn media_total() -> u64 {
        64 * 1024 * 1024
    }

    /// Everything read from one package, uncompressed.
    #[must_use]
    pub const fn uncompressed() -> u64 {
        128 * 1024 * 1024
    }

    /// An entry that expands past [`Self::ratio_floor`] bytes may expand at
    /// most this many times its compressed size.
    #[must_use]
    pub const fn ratio() -> u64 {
        100
    }

    /// An entry expanding past this many bytes is held to [`Self::ratio`].
    #[must_use]
    pub const fn ratio_floor() -> u64 {
        1024 * 1024
    }

    /// The consolidated document sent to the browser; pictures travel base64
    /// in it.
    #[must_use]
    pub const fn html() -> usize {
        128 * 1024 * 1024
    }

    /// The same limit `losos-mdx` applies to a source before it is parsed.
    #[must_use]
    pub const fn mdx() -> usize {
        1024 * 1024
    }
}
