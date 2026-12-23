//! Images that come packed with xz or gzip.

use std::io::Read as _;
use std::path::Path;

use anyhow::Context as _;

use crate::program::Program;

/// How a downloaded file is packed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Packing {
    None,
    Xz,
    Gzip,
}

impl Packing {
    /// Tell from the file's first bytes.
    ///
    /// # Errors
    /// The file cannot be read.
    pub(crate) fn of(file: &Path) -> anyhow::Result<Self> {
        let mut head = Vec::new();
        std::fs::File::open(file)
            .and_then(|open| open.take(6).read_to_end(&mut head))
            .with_context(|| format!("reading {}", file.display()))?;
        Ok(Self::of_bytes(&head))
    }

    fn of_bytes(head: &[u8]) -> Self {
        if head.starts_with(b"\xfd7zXZ\0") {
            Self::Xz
        } else if head.starts_with(&[0x1f, 0x8b]) {
            Self::Gzip
        } else {
            Self::None
        }
    }

    /// Unpack `file` in its own place, as the guest's user, into at most
    /// `room` bytes: a few packed ones can stand for any number.
    ///
    /// # Errors
    /// The file is damaged or too large, or the volume is full.
    pub(crate) async fn undo(self, file: &Path, room: u64) -> anyhow::Result<()> {
        let name = match self {
            Self::None => return Ok(()),
            Self::Xz => "xz",
            Self::Gzip => "gzip",
        };
        let plain = file.with_extension("plain");
        let mut command = Program::new(name, &["--decompress", "--stdout"]).as_guest();
        command.stdin(std::fs::File::open(file)?);
        Program::into_file(command, &plain, room).await?;
        std::fs::rename(&plain, file).context("keeping the unpacked image")
    }
}

#[cfg(test)]
mod tests {
    use super::Packing;

    #[test]
    fn packing_is_told_from_the_first_bytes() {
        assert_eq!(Packing::of_bytes(b"\xfd7zXZ\0"), Packing::Xz);
        assert_eq!(Packing::of_bytes(&[0x1f, 0x8b, 8, 0, 0, 0]), Packing::Gzip);
        assert_eq!(Packing::of_bytes(b"QFI\xfb\0\0"), Packing::None);
        assert_eq!(Packing::of_bytes(b""), Packing::None);
    }
}
