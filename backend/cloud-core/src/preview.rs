//! Which pictures get a thumbnail, at which sizes, and under which names
//! the drawn ones are kept.

use alloc::format;
use alloc::string::String;

/// How large a picture may be: a crafted file must not take the box's
/// memory.
#[derive(Debug, Clone, Copy)]
pub enum PictureLimit {
    /// The most pixels decoded.
    Pixels = 80_000_000,
    /// The longest file read.
    Bytes = 100 << 20,
}

impl PictureLimit {
    #[must_use]
    pub const fn value(self) -> u64 {
        self as u64
    }

    /// Whether a picture of this many pixels is not decoded.
    #[must_use]
    pub fn too_many_pixels(width: u32, height: u32) -> bool {
        u64::from(width) * u64::from(height) > Self::Pixels.value()
    }
}

/// One content's thumbnail at one size.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(new)]
pub struct Preview<'a> {
    etag: &'a str,
    size: u32,
}

impl Preview<'_> {
    /// Whether the server can draw a thumbnail of this kind of file.
    #[must_use]
    pub fn can_draw(mime: &str) -> bool {
        matches!(
            mime,
            "image/jpeg" | "image/png" | "image/gif" | "image/webp" | "image/bmp" | "image/tiff"
        )
    }

    /// The size drawn for a request: rounded up to the next of a few.
    #[must_use]
    pub fn size_for(asked: u32) -> u32 {
        [64, 256, 512, 1024]
            .into_iter()
            .find(|size| *size >= asked)
            .unwrap_or(1024)
    }

    /// The thumbnail's own `ETag`, quoted.
    #[must_use]
    pub fn tag(&self) -> String {
        format!("\"p{}-{}\"", self.etag, self.size)
    }

    /// The name it is kept under: `<size>-<etag>.<ext>`, so a new content
    /// never meets an old picture. PNG is for pictures with transparency.
    #[must_use]
    pub fn file_name(&self, png: bool) -> String {
        let ext = if png { "png" } else { "jpg" };
        format!("{}-{}.{ext}", self.size, self.etag)
    }

    /// Whether the kept picture `name` is of the content `etag`.
    #[must_use]
    pub fn is_current(name: &str, etag: &str) -> bool {
        name.split_once('-')
            .and_then(|(_, rest)| rest.rsplit_once('.'))
            .is_some_and(|(tag, _)| tag == etag)
    }
}

#[cfg(test)]
mod tests;
