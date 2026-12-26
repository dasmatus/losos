//! What a file is written in.

use alloc::string::{String, ToString};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Format {
    Html,
    Css,
    /// A script of a widget.
    JavaScript,
    /// A mini-app.
    Jsx,
    /// The page of this name.
    Mdx(String),
}

impl Format {
    /// `html`, `css`, `javascript`, `jsx`, or `mdx:` and a page's name.
    #[must_use]
    pub fn named(name: &str) -> Option<Format> {
        match name {
            "html" => Some(Format::Html),
            "css" => Some(Format::Css),
            "javascript" => Some(Format::JavaScript),
            "jsx" => Some(Format::Jsx),
            _ => {
                let page = name.strip_prefix("mdx:")?;
                Some(Format::Mdx(page.to_string()))
            }
        }
    }
}
