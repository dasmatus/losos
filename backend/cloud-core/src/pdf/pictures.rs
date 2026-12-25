//! A document's pictures, put inside the page as `data:` addresses before
//! `WeasyPrint` sees it: the maker has no network and no files, so a picture
//! it had to fetch would be missing. A picture beside the document (or
//! inside a packed one) is read; anything else is left out of the PDF.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use base64::engine::general_purpose::STANDARD;
use base64::Engine;

/// The pictures of one page, read through `read` by the name the document
/// gives each, and how many bytes of them are in so far.
pub struct Pictures<'a> {
    /// Reads a picture by its name, or `None` when there is none.
    pub read: &'a mut dyn FnMut(&str) -> Option<Vec<u8>>,
    pub used: usize,
}

impl Pictures<'_> {
    /// The type a picture's name says, or None for one a PDF does not take.
    fn mime(name: &str) -> Option<&'static str> {
        let ext = name.rsplit_once('.')?.1.to_ascii_lowercase();
        match ext.as_str() {
            "png" => Some("image/png"),
            "jpg" | "jpeg" => Some("image/jpeg"),
            "gif" => Some("image/gif"),
            "webp" => Some("image/webp"),
            "svg" => Some("image/svg+xml"),
            _ => None,
        }
    }

    /// The `src` a picture gets: its bytes as a `data:` address, or nothing.
    /// At most 64 MiB of pictures in all, as a packed document holds.
    fn source(&mut self, src: &str) -> String {
        let raw = src.replace("&amp;", "&");
        let name = percent_encoding::percent_decode_str(&raw).decode_utf8_lossy();
        let local = !name.contains(':') && !name.starts_with('/') && !name.contains("..");
        let used = self.used;
        let found = Self::mime(&name)
            .filter(|_| local)
            .and_then(|mime| (self.read)(&name).map(|bytes| (mime, bytes)))
            .filter(|(_, bytes)| used + bytes.len() <= 64 << 20);
        match found {
            Some((mime, bytes)) => {
                self.used += bytes.len();
                let data = STANDARD.encode(bytes);
                format!("data:{mime};base64,{data}")
            }
            None => String::new(),
        }
    }

    /// `html` with every picture's `src` replaced by its bytes.
    pub fn inline(&mut self, html: &str) -> String {
        let mut out = String::with_capacity(html.len());
        let mut rest = html;
        while let Some(at) = rest.find("<img ") {
            let (before, tag) = rest.split_at(at);
            out.push_str(before);
            let end = tag.find('>').map_or(tag.len(), |close| close + 1);
            let (tag, after) = tag.split_at(end);
            match tag.find(" src=\"") {
                Some(attribute) => {
                    let value_at = attribute + 6;
                    let len = tag[value_at..].find('"').unwrap_or(0);
                    out.push_str(&tag[..value_at]);
                    out.push_str(&self.source(&tag[value_at..value_at + len]));
                    out.push_str(&tag[value_at + len..]);
                }
                None => out.push_str(tag),
            }
            rest = after;
        }
        out.push_str(rest);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::Pictures;
    use alloc::string::{String, ToString};
    use alloc::vec::Vec;

    fn inline(html: &str, read: &mut dyn FnMut(&str) -> Option<Vec<u8>>) -> String {
        Pictures { read, used: 0 }.inline(html)
    }

    #[test]
    fn a_picture_beside_the_document_goes_inside() {
        let html = "<p><img src=\"tent%20a.png\" alt=\"Tent\"></p>";
        let out = inline(html, &mut |name| {
            (name == "tent a.png").then(|| b"PNG".to_vec())
        });
        assert_eq!(
            out,
            "<p><img src=\"data:image/png;base64,UE5H\" alt=\"Tent\"></p>"
        );
    }

    #[test]
    fn a_picture_from_elsewhere_is_left_out() {
        let mut asked = Vec::new();
        let mut read = |name: &str| {
            asked.push(name.to_string());
            Some(b"x".to_vec())
        };
        let out = inline(
            "<img src=\"https://x.example/a.png\"><img src=\"../b.png\"><img src=\"c.exe\">",
            &mut read,
        );
        assert_eq!(out, "<img src=\"\"><img src=\"\"><img src=\"\">");
        assert!(asked.is_empty(), "{asked:?}");
    }
}
