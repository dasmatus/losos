//! The parts and pictures taken from a package, and the one HTML document
//! they make.

use super::escape::Escape;
use super::markup::Markup;
use super::{ImportError, ImportLimits, Page};
use crate::picture::PictureType;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use base64::Engine;

/// One consolidated HTML document, for the browser to convert.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, take(html))]
pub struct PreparedOffice {
    name: String,
    target: String,
    html: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Part {
    path: String,
    content: String,
    main: bool,
    sheet: Option<String>,
    slide: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Media {
    path: String,
    name: String,
    bytes: Vec<u8>,
}

/// What was selected from one package so far, in document order.
#[derive(Debug, Default)]
pub struct Selection {
    parts: Vec<Part>,
    media: Vec<Media>,
}

impl Selection {
    /// A plain text file as its only part.
    #[must_use]
    pub fn plain_text(bytes: &[u8]) -> Self {
        let text = String::from_utf8_lossy(bytes);
        let mut selection = Self::default();
        selection.main("text/plain", Escape::text(&text));
        selection
    }

    /// A supporting part: styles, relationships, notes.
    pub fn template(&mut self, path: &str, content: String) {
        self.push(path, content, false);
    }

    /// The part that holds the document.
    pub fn main(&mut self, path: &str, content: String) {
        self.push(path, content, true);
    }

    /// One sheet or slide of the document.
    pub fn page(&mut self, page: Page, content: String) {
        self.parts.push(Part {
            path: page.path().clone(),
            content,
            main: true,
            sheet: page.sheet().clone(),
            slide: page.into_slide(),
        });
    }

    pub fn picture(&mut self, path: String, name: String, bytes: Vec<u8>) {
        self.media.push(Media { path, name, bytes });
    }

    fn push(&mut self, path: &str, content: String, main: bool) {
        self.parts.push(Part {
            path: path.to_string(),
            content,
            main,
            sheet: None,
            slide: None,
        });
    }

    /// The consolidated document of the file `name`.
    /// # Errors
    /// When it is over the limit.
    pub fn prepare(
        self,
        name: &str,
        ext: &str,
        target: &str,
    ) -> Result<PreparedOffice, ImportError> {
        let html = self.html(name, ext, target);
        if html.len() > ImportLimits::html() {
            return Err(ImportError::HtmlTooLarge);
        }
        Ok(PreparedOffice {
            name: name.to_string(),
            target: target.to_string(),
            html,
        })
    }

    fn html(mut self, name: &str, ext: &str, target: &str) -> String {
        let mut html = String::with_capacity(64 * 1024);
        html.push_str("<section");
        Self::attribute(&mut html, "id", "office");
        Self::attribute(&mut html, "data-name", name);
        Self::attribute(&mut html, "data-ext", ext);
        Self::attribute(&mut html, "data-target", target);
        html.push('>');
        for part in &self.parts {
            part.write(&mut html);
        }
        self.media.sort_by(|left, right| left.path.cmp(&right.path));
        for file in self.media {
            html.push_str("<template");
            Self::attribute(&mut html, "data-losos-media", &file.path);
            Self::attribute(&mut html, "data-losos-name", &file.name);
            Self::attribute(&mut html, "data-mime", PictureType::imported(&file.name));
            html.push('>');
            html.push_str(&base64::engine::general_purpose::STANDARD.encode(file.bytes));
            html.push_str("</template>");
        }
        html.push_str("</section>");
        html
    }

    fn attribute(html: &mut String, name: &str, value: &str) {
        html.push(' ');
        html.push_str(name);
        html.push_str("=\"");
        html.push_str(&Escape::attr(value));
        html.push('"');
    }
}

impl Part {
    fn write(&self, html: &mut String) {
        let element = if self.main { "main" } else { "template" };
        html.push('<');
        html.push_str(element);
        Selection::attribute(html, "data-losos-part", &self.path);
        if let Some(sheet) = &self.sheet {
            Selection::attribute(html, "data-losos-sheet", sheet);
        }
        if let Some(slide) = &self.slide {
            Selection::attribute(html, "data-losos-slide", slide);
        }
        html.push('>');
        html.push_str(&Markup::embedded(&self.content));
        html.push_str("</");
        html.push_str(element);
        html.push('>');
    }
}
