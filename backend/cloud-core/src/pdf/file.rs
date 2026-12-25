//! The document's file and the PDF's: which files have pages, what they and
//! the pictures in them are called, and what counts as a finished PDF.

use alloc::string::String;
use core::fmt::Write as _;
use losos_convert::Signed;

/// The document's file, by its name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Source;

impl Source {
    /// Whether a file with this extension is a document that has pages.
    #[must_use]
    pub fn has_pages(ext: &str) -> bool {
        matches!(
            ext,
            "paper" | "paperx" | "tmplt" | "tmpltx" | "md" | "markdown" | "note"
        )
    }

    /// The name without its extension.
    #[must_use]
    pub fn stem(name: &str) -> &str {
        name.rsplit_once('.').map_or(name, |(stem, _)| stem)
    }

    /// What a packed document calls a picture its text names.
    #[must_use]
    pub fn member(name: &str) -> &str {
        name.trim_start_matches("./").trim_start_matches("media/")
    }
}

/// What the PDF maker gave.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Made;

impl Made {
    /// The largest PDF taken from the maker.
    #[must_use]
    pub const fn limit() -> u64 {
        128 << 20
    }

    /// Whether `out` is a PDF to hand on.
    ///
    /// # Errors
    /// What is wrong with it.
    pub fn check(out: &[u8]) -> Result<(), &'static str> {
        if out.len().signed() > Self::limit().signed() {
            return Err("the PDF is over 128 MiB");
        }
        if !out.starts_with(b"%PDF-") {
            return Err("the maker gave no PDF");
        }
        Ok(())
    }

    /// The name for `filename*=UTF-8''`: RFC 5987's attr-char as it is,
    /// every other byte as `%XX`.
    #[must_use]
    pub fn encoded_name(name: &str) -> String {
        let mut out = String::with_capacity(name.len());
        for byte in name.bytes() {
            if byte.is_ascii_alphanumeric() || b".-_".contains(&byte) {
                out.push(char::from(byte));
            } else {
                let _ = write!(out, "%{byte:02X}");
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::{Made, Source};

    #[test]
    fn the_name_is_encoded_for_the_header() {
        assert_eq!(
            Made::encoded_name("Záhrada a-b_c.pdf"),
            "Z%C3%A1hrada%20a-b_c.pdf"
        );
    }

    #[test]
    fn names_lose_what_is_not_theirs() {
        assert_eq!(Source::stem("Plan.v2.paper"), "Plan.v2");
        assert_eq!(Source::stem("Plan"), "Plan");
        assert_eq!(Source::member("./media/tent.png"), "tent.png");
        assert!(Source::has_pages("md") && !Source::has_pages("grid"));
    }

    #[test]
    fn only_a_pdf_is_a_pdf() {
        assert_eq!(Made::check(b"%PDF-1.7"), Ok(()));
        assert_eq!(Made::check(b"Traceback"), Err("the maker gave no PDF"));
    }
}
