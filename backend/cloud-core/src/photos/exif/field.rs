//! One tag of a picture as a person reads it. The maker's private notes and
//! the embedded thumbnail are left out: they are long, binary and say
//! nothing a person reads.

use alloc::string::{String, ToString};
use serde::{Deserialize, Serialize};

/// One tag as a person reads it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get)]
pub struct Field {
    /// `picture`, `camera`, `place` or `other`.
    group: String,
    name: String,
    value: String,
}

/// The part of the EXIF block a tag is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Block {
    Gps,
    Tiff,
    Exif,
    Other,
}

impl Block {
    fn group(self, name: &str) -> &'static str {
        match self {
            Block::Gps => "place",
            Block::Tiff if matches!(name, "Make" | "Model") => "camera",
            Block::Tiff => "picture",
            Block::Exif => "camera",
            Block::Other => "other",
        }
    }
}

impl Field {
    /// Whether the tag called `name` is listed at all; `binary` is its
    /// length when its value has no type. Left out are blobs, pointers into
    /// the file and the thumbnail's.
    #[must_use]
    pub fn listed(name: &str, binary: Option<usize>) -> bool {
        let skipped = matches!(
            name,
            "MakerNote"
                | "JPEGInterchangeFormat"
                | "JPEGInterchangeFormatLength"
                | "ExifVersion"
                | "FlashpixVersion"
                | "InteroperabilityIndex"
                | "InteroperabilityVersion"
                | "ComponentsConfiguration"
                | "StripOffsets"
                | "StripByteCounts"
        );
        !skipped && binary.is_none_or(|length| length <= 64)
    }

    /// The tag called `name` with its value as `shown`, or nothing when the
    /// value is empty.
    #[must_use]
    pub fn new(block: Block, name: String, shown: &str) -> Option<Self> {
        let value = shown.trim().trim_matches('"').trim();
        (!value.is_empty()).then(|| Field {
            group: block.group(&name).into(),
            value: Self::shorten(value),
            name,
        })
    }

    /// The value, cut after 200 characters.
    fn shorten(value: &str) -> String {
        let longest = 200;
        if value.chars().count() <= longest {
            value.to_string()
        } else {
            let mut cut: String = value.chars().take(longest).collect();
            cut.push('…');
            cut
        }
    }
}
