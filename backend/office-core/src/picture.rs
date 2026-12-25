//! The MIME type a picture gets from its extension.

/// Reads a picture's MIME type off its name.
pub struct PictureType;

impl PictureType {
    /// In a packed document: `png`/`jpg`/`jpeg`/`gif`/`webp`/`svg`/`bmp`,
    /// else `application/octet-stream`.
    #[must_use]
    pub fn packed(name: &str) -> &'static str {
        let ext = name
            .rsplit_once('.')
            .map(|(_, ext)| ext.to_ascii_lowercase());
        match ext.as_deref() {
            Some("png") => "image/png",
            Some("jpg" | "jpeg") => "image/jpeg",
            Some("gif") => "image/gif",
            Some("webp") => "image/webp",
            Some("svg") => "image/svg+xml",
            Some("bmp") => "image/bmp",
            _ => "application/octet-stream",
        }
    }

    /// In a package to import: the same types and Windows metafiles.
    #[must_use]
    pub fn imported(name: &str) -> &'static str {
        let ext = name
            .rsplit_once('.')
            .map(|(_, ext)| ext.to_ascii_lowercase());
        match ext.as_deref() {
            Some("emf") => "image/x-emf",
            Some("wmf") => "image/x-wmf",
            _ => Self::packed(name),
        }
    }
}
