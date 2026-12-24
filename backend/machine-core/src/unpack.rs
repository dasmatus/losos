//! Images that come packed with xz or gzip.

use crate::program::Program;

/// How a downloaded file is packed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Packing {
    None,
    Xz,
    Gzip,
}

impl Packing {
    /// Tell from the file's first six bytes.
    #[must_use]
    pub fn of(head: &[u8]) -> Self {
        if head.starts_with(b"\xfd7zXZ\0") {
            Self::Xz
        } else if head.starts_with(&[0x1f, 0x8b]) {
            Self::Gzip
        } else {
            Self::None
        }
    }

    /// What unpacks it from its input to its output, if it is packed.
    #[must_use]
    pub fn program(self) -> Option<Program> {
        let name = match self {
            Self::None => return None,
            Self::Xz => "xz",
            Self::Gzip => "gzip",
        };
        Some(Program::new(name, &["--decompress", "--stdout"]))
    }
}

#[cfg(test)]
mod tests {
    use super::Packing;

    #[test]
    fn packing_is_told_from_the_first_bytes() {
        assert_eq!(Packing::of(b"\xfd7zXZ\0"), Packing::Xz);
        assert_eq!(Packing::of(&[0x1f, 0x8b, 8, 0, 0, 0]), Packing::Gzip);
        assert_eq!(Packing::of(b"QFI\xfb\0\0"), Packing::None);
        assert_eq!(Packing::of(b""), Packing::None);
    }
}
