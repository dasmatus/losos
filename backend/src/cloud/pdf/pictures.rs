//! A document's pictures, put inside the page as `data:` addresses before
//! WeasyPrint sees it: the maker has no network and no files, so a picture
//! it had to fetch would be missing. A picture beside the document (or
//! inside a packed one) is read; anything else is left out of the PDF.

use base64::Engine;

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
fn source(src: &str, read: &mut dyn FnMut(&str) -> Option<Vec<u8>>, used: &mut usize) -> String {
    let raw = src.replace("&amp;", "&");
    let name = percent_encoding::percent_decode_str(&raw).decode_utf8_lossy();
    let local = !name.contains(':') && !name.starts_with('/') && !name.contains("..");
    let found = mime(&name)
        .filter(|_| local)
        .and_then(|m| read(&name).map(|bytes| (m, bytes)))
        .filter(|(_, bytes)| *used + bytes.len() <= 64 << 20);
    match found {
        Some((m, bytes)) => {
            *used += bytes.len();
            let data = base64::engine::general_purpose::STANDARD.encode(bytes);
            format!("data:{m};base64,{data}")
        }
        None => String::new(),
    }
}

/// `html` with every picture's `src` replaced by its bytes, read through
/// `read` by the name the document gives it.
pub(super) fn inline(html: &str, read: &mut dyn FnMut(&str) -> Option<Vec<u8>>) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    let mut used = 0usize;
    while let Some(at) = rest.find("<img ") {
        let (before, tag) = rest.split_at(at);
        out.push_str(before);
        let end = tag.find('>').map_or(tag.len(), |e| e + 1);
        let (tag, after) = tag.split_at(end);
        match tag.find(" src=\"") {
            Some(s) => {
                let value_at = s + 6;
                let len = tag[value_at..].find('"').unwrap_or(0);
                out.push_str(&tag[..value_at]);
                out.push_str(&source(&tag[value_at..value_at + len], read, &mut used));
                out.push_str(&tag[value_at + len..]);
            }
            None => out.push_str(tag),
        }
        rest = after;
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::inline;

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
