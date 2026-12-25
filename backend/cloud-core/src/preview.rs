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
#[derive(Debug, Clone, Copy)]
pub struct Preview<'a> {
    pub etag: &'a str,
    pub size: u32,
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
mod tests {
    use super::*;

    #[test]
    fn a_size_is_rounded_up_to_one_that_is_drawn() {
        let sizes = [1, 64, 65, 512, 1000, 5000].map(Preview::size_for);
        assert_eq!(sizes, [64, 64, 256, 512, 1024, 1024]);
    }

    #[test]
    fn a_kept_picture_knows_its_content() {
        let preview = Preview {
            etag: "e-2.x",
            size: 256,
        };
        assert_eq!(preview.tag(), "\"pe-2.x-256\"");
        assert_eq!(preview.file_name(true), "256-e-2.x.png");
        assert!(Preview::is_current(&preview.file_name(false), "e-2.x"));
        assert!(!Preview::is_current("256-e1.jpg", "e2"));
        assert!(!Preview::is_current("odd", "odd"));
    }

    #[test]
    fn a_huge_picture_is_not_decoded() {
        assert!(!PictureLimit::too_many_pixels(8000, 10_000));
        assert!(PictureLimit::too_many_pixels(u32::MAX, u32::MAX));
        assert!(Preview::can_draw("image/webp"));
        assert!(!Preview::can_draw("image/svg+xml"));
    }
}
