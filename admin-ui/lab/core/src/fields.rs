//! The text fields of a card, and how long each may be.

use crate::model::Node;
use crate::style::Limit;
use alloc::string::String;

/// A text field of a card and the most characters it may hold.
#[derive(Clone, Copy)]
pub(crate) enum TextField {
    Text,
    File,
    Subpath,
    Url,
    Label,
    Picture,
}

impl TextField {
    pub(crate) fn all() -> [TextField; 6] {
        [
            TextField::Text,
            TextField::File,
            TextField::Subpath,
            TextField::Url,
            TextField::Label,
            TextField::Picture,
        ]
    }
    pub(crate) fn key(self) -> &'static str {
        match self {
            TextField::Text => "text",
            TextField::File => "file",
            TextField::Subpath => "subpath",
            TextField::Url => "url",
            TextField::Label => "label",
            TextField::Picture => "background",
        }
    }
    pub(crate) fn max(self) -> usize {
        match self {
            TextField::Text => 100_000,
            TextField::Url => 4_000,
            TextField::File | TextField::Picture => 2_000,
            TextField::Subpath | TextField::Label => Limit::LabelChars.get(),
        }
    }
    pub(crate) fn slot(self, n: &mut Node) -> &mut Option<String> {
        match self {
            TextField::Text => &mut n.text,
            TextField::File => &mut n.file,
            TextField::Subpath => &mut n.subpath,
            TextField::Url => &mut n.url,
            TextField::Label => &mut n.label,
            TextField::Picture => &mut n.background,
        }
    }
}
