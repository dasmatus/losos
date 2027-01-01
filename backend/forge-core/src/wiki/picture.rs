//! The pictures a wiki's pages show from its own repository.

/// A picture kept in the wiki.
pub struct Picture;

impl Picture {
    /// The largest one a page may show, in bytes.
    #[must_use]
    pub fn most_bytes() -> usize {
        16 * 1024 * 1024
    }

    /// Its content type: raster images only, so nothing served here runs on
    /// the box's origin.
    #[must_use]
    pub fn content_type(path: &str) -> Option<&'static str> {
        let ext = path.rsplit_once('.')?.1.to_ascii_lowercase();
        Some(match ext.as_str() {
            "png" => "image/png",
            "jpg" | "jpeg" => "image/jpeg",
            "gif" => "image/gif",
            "webp" => "image/webp",
            "avif" => "image/avif",
            _ => return None,
        })
    }

    /// Its content type by its first bytes, for one another site sent: the
    /// same raster images, whatever the site calls them.
    #[must_use]
    pub fn told_by_bytes(bytes: &[u8]) -> Option<&'static str> {
        let has = |at: usize, what: &[u8]| bytes.get(at..at + what.len()) == Some(what);
        Some(if has(0, b"\x89PNG\r\n\x1a\n") {
            "image/png"
        } else if has(0, b"\xff\xd8\xff") {
            "image/jpeg"
        } else if has(0, b"GIF87a") || has(0, b"GIF89a") {
            "image/gif"
        } else if has(0, b"RIFF") && has(8, b"WEBP") {
            "image/webp"
        } else if has(4, b"ftypavif") || has(4, b"ftypavis") {
            "image/avif"
        } else {
            return None;
        })
    }
}

#[cfg(test)]
mod tests;
