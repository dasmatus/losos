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
}

#[cfg(test)]
mod tests;
