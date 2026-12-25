//! What a `.sheets` file may be at most.

/// The bounds of one archive.
#[derive(Clone, Copy, Debug)]
pub enum ArchiveLimit {
    /// Three members now; a few extra are harmless, but not an unbounded tree.
    Entries = 16,
    /// A workbook file is at most 32 MiB compressed.
    Input = 32 * 1024 * 1024,
    /// One member, unpacked.
    Entry = 64 * 1024 * 1024,
    /// No archive may expand past 256 MiB, whatever its header claims.
    Extract = 256 * 1024 * 1024,
}
