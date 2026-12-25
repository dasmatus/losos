//! Which parts of each legacy format carry the document, in the order the
//! browser wants them.

use super::paths::PartPath;
use super::xml::Xml;
use super::ImportError;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// What a file to import is read as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// Text, taken as it is.
    Text,
    /// A ZIP package of XML parts.
    Package(Format),
}

impl Source {
    /// What files of this extension, in lower case, are read as.
    /// # Errors
    /// When the importer does not read them.
    pub fn of(ext: &str) -> Result<Source, ImportError> {
        Ok(match ext {
            "docx" | "docm" | "dotx" => Source::Package(Format::Document),
            "xlsx" | "xlsm" | "xlsb" => Source::Package(Format::Workbook),
            "pptx" | "pptm" | "ppsx" => Source::Package(Format::Presentation),
            "odt" | "ods" | "odp" | "odg" => Source::Package(Format::OpenDocument),
            "txt" | "csv" | "md" | "markdown" => Source::Text,
            _ => return Err(ImportError::Unsupported(ext.to_string())),
        })
    }
}

/// The package formats, by how their parts are laid out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// Microsoft Word.
    Document,
    /// Microsoft Excel.
    Workbook,
    /// Microsoft `PowerPoint`.
    Presentation,
    /// Every `OpenDocument` format.
    OpenDocument,
}

/// One sheet or slide the index part names.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, take)]
pub struct Page {
    path: String,
    /// The sheet's name.
    sheet: Option<String>,
    /// The slide's place, from 1.
    slide: Option<String>,
}

impl Page {
    /// The slide's relationships part, which goes in before every slide.
    #[must_use]
    pub fn relations(&self) -> Option<String> {
        self.slide.as_ref().map(|_| PartPath::relations(&self.path))
    }
}

impl Format {
    /// Supporting parts that come before the document, each if present.
    #[must_use]
    pub fn before(self) -> &'static [&'static str] {
        match self {
            Format::Document => &[
                "word/styles.xml",
                "word/numbering.xml",
                "word/_rels/document.xml.rels",
            ],
            Format::Workbook => &[
                "xl/workbook.xml",
                "xl/_rels/workbook.xml.rels",
                "xl/sharedStrings.xml",
                "xl/styles.xml",
            ],
            Format::Presentation => &["ppt/presentation.xml", "ppt/_rels/presentation.xml.rels"],
            Format::OpenDocument => &["styles.xml", "meta.xml", "META-INF/manifest.xml"],
        }
    }

    /// The one part that holds the document, which must be there.
    #[must_use]
    pub fn main(self) -> Option<&'static str> {
        match self {
            Format::Document => Some("word/document.xml"),
            Format::OpenDocument => Some("content.xml"),
            Format::Workbook | Format::Presentation => None,
        }
    }

    /// Supporting parts that come after [`Self::main`], each if present.
    #[must_use]
    pub fn after(self) -> &'static [&'static str] {
        match self {
            Format::Document => &[
                "word/footnotes.xml",
                "word/endnotes.xml",
                "word/comments.xml",
                "word/commentsExtended.xml",
            ],
            Format::Workbook | Format::Presentation | Format::OpenDocument => &[],
        }
    }

    /// The part that lists the sheets or slides, which must be there, and its
    /// relationships.
    #[must_use]
    pub fn index(self) -> Option<(&'static str, &'static str)> {
        match self {
            Format::Workbook => Some(("xl/workbook.xml", "xl/_rels/workbook.xml.rels")),
            Format::Presentation => {
                Some(("ppt/presentation.xml", "ppt/_rels/presentation.xml.rels"))
            }
            Format::Document | Format::OpenDocument => None,
        }
    }

    /// The sheets or slides in the order the index part lists them, not the
    /// order of their file names.
    /// # Errors
    /// When there is none.
    pub fn pages(self, index: &str, relationships: &str) -> Result<Vec<Page>, ImportError> {
        let targets = Xml::relationships(relationships);
        let (tag_name, base, folder) = match self {
            Format::Workbook => ("sheet", "xl", "xl/worksheets"),
            Format::Presentation => ("sldId", "ppt", "ppt/slides"),
            Format::Document | Format::OpenDocument => return Ok(Vec::new()),
        };
        let mut pages: Vec<Page> = Vec::new();
        for tag in Xml::tags_named(index, tag_name) {
            let sheet = Xml::attr(&tag, "name");
            if self == Format::Workbook && sheet.is_none() {
                continue;
            }
            let Some(target) = Xml::attr(&tag, "r:id").and_then(|id| targets.get(&id)) else {
                continue;
            };
            let Some(path) = PartPath::resolve(base, target) else {
                continue;
            };
            let inside = path
                .strip_prefix(folder)
                .is_some_and(|rest| rest.starts_with('/'));
            if !inside || !PartPath::is_xml(&path) {
                continue;
            }
            let slide = (self == Format::Presentation).then(|| (pages.len() + 1).to_string());
            pages.push(Page {
                path,
                sheet: sheet.filter(|_| self == Format::Workbook),
                slide,
            });
        }
        if pages.is_empty() {
            return Err(ImportError::MissingPart(folder.to_string()));
        }
        Ok(pages)
    }
}

mod listed;
#[cfg(test)]
mod tests;
