//! What a file is, by its name alone, and which parts of it hold its text.

use super::limits::ReadLimit;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

mod extensions;

/// How a file is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Plain,
    Markup,
    Odf,
    Docx,
    Xlsx,
    Pptx,
    Pdf,
    /// Not text, by its name: not opened.
    Skip,
    /// Unknown by name: read if it looks like text.
    Sniff,
}

impl Kind {
    /// What to do with a file, by its name alone.
    #[must_use]
    pub fn of(name: &str) -> Self {
        let lower = name.to_ascii_lowercase();
        let ext = match lower.rsplit_once('.') {
            Some((stem, ext)) if !stem.is_empty() => ext,
            // `Dockerfile`, `Makefile`, `README`: no extension, so look.
            _ => return Self::Sniff,
        };
        let is = |list: &[&str]| list.contains(&ext);
        if is(Self::plain()) || is(Self::code()) {
            Self::Plain
        } else if is(Self::markup()) {
            Self::Markup
        } else if is(Self::odf()) {
            Self::Odf
        } else if is(Self::docx()) {
            Self::Docx
        } else if is(Self::xlsx()) {
            Self::Xlsx
        } else if is(Self::pptx()) {
            Self::Pptx
        } else if ext == "pdf" {
            Self::Pdf
        } else if is(Self::skip()) {
            Self::Skip
        } else {
            Self::Sniff
        }
    }

    /// The members of an office document's zip that hold its text, in order;
    /// `names` are the zip's own.
    #[must_use]
    pub fn members(self, names: impl Iterator<Item: AsRef<str>>) -> Vec<String> {
        let fixed: &[&str] = match self {
            Self::Odf => &["content.xml"],
            Self::Docx => &[
                "word/document.xml",
                "word/footnotes.xml",
                "word/endnotes.xml",
            ],
            Self::Xlsx => &["xl/sharedStrings.xml"],
            _ => return Self::slides(names),
        };
        fixed.iter().map(ToString::to_string).collect()
    }

    /// A presentation's slides in order: slide1.xml, slide2.xml, ... slide10.xml.
    fn slides(names: impl Iterator<Item: AsRef<str>>) -> Vec<String> {
        let mut found: Vec<(u32, String)> = names
            .filter_map(|name| {
                let name = name.as_ref();
                let number = name
                    .strip_prefix("ppt/slides/slide")?
                    .strip_suffix(".xml")?;
                Some((number.parse().ok()?, name.to_string()))
            })
            .collect();
        found.sort();
        found
            .into_iter()
            .take(ReadLimit::Slides as usize)
            .map(|(_, name)| name)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::Kind;

    #[test]
    fn kinds_by_name() {
        assert_eq!(Kind::of("notes.MD"), Kind::Plain);
        assert_eq!(Kind::of("Report.docx"), Kind::Docx);
        assert_eq!(Kind::of("budget.ods"), Kind::Odf);
        assert_eq!(Kind::of("scan.pdf"), Kind::Pdf);
        assert_eq!(Kind::of("holiday.JPG"), Kind::Skip);
        assert_eq!(Kind::of("Makefile"), Kind::Sniff);
        assert_eq!(Kind::of(".bashrc"), Kind::Sniff);
        assert_eq!(Kind::of("data.weird"), Kind::Sniff);
    }

    #[test]
    fn slides_are_read_by_number() {
        let names = [
            "ppt/slides/slide10.xml",
            "ppt/slides/slide2.xml",
            "ppt/slides/_rels/slide2.xml.rels",
            "ppt/presentation.xml",
        ];
        assert_eq!(
            Kind::Pptx.members(names.into_iter()),
            ["ppt/slides/slide2.xml", "ppt/slides/slide10.xml"]
        );
        assert_eq!(Kind::Odf.members(names.into_iter()), ["content.xml"]);
    }
}
