//! How a block or an element is shown, and what choosing it writes.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

use losos_editor_core::{Offer, Sort};
use losos_mdx::Element;

use super::{Part, Takes};

impl Part {
    /// Whether an element has something between two tags.
    pub(super) fn holds(element: Element) -> bool {
        !matches!(
            element,
            Element::Figure
                | Element::Embed
                | Element::PageBreak
                | Element::TableOfContents
                | Element::ListOfFigures
                | Element::Ref
                | Element::PageNumber
                | Element::Equation
                | Element::Chart
                | Element::Mention
                | Element::Date
                | Element::Issue
                | Element::Board
                | Element::Br
        )
    }

    /// Whether it is an HTML element, which stands inside a line.
    pub(super) fn is_plain(&self) -> bool {
        self.name
            .starts_with(|letter: char| letter.is_ascii_lowercase())
    }

    pub(super) fn shape(&self) -> String {
        let props = self.props.keys().map(String::as_str);
        let words: Vec<&str> = core::iter::once(self.name.as_str()).chain(props).collect();
        let end = if self.holds { "" } else { " /" };
        format!("<{}{end}>", words.join(" "))
    }

    /// As a tag with the props it needs; `opens` when its `<` is not written.
    pub(super) fn offer(&self, opens: bool) -> Offer {
        let needed = self.needed.iter().enumerate();
        let needed = needed.map(|(at, prop)| format!("{prop}=\"${{{}}}\"", at + 1));
        let words: Vec<String> = core::iter::once(self.name.clone()).chain(needed).collect();
        let tag = words.join(" ");
        let next = self.needed.len() + 1;
        let tag = if self.holds {
            format!("{tag}>${{{next}}}</{}>", self.name)
        } else {
            format!("{tag} />")
        };
        Offer::build()
            .name(self.name.clone())
            .sort(Sort::Class)
            .shape(self.shape())
            .snippet(if opens { format!("<{tag}") } else { tag })
            .about(Some(self.about.clone()))
            .done()
    }

    /// The key of a prop's description, which only blocks have.
    pub(super) fn prop_about(&self, prop: &str) -> Option<String> {
        let block = self.about.starts_with("pages.");
        block.then(|| format!("{}.{prop}", self.about))
    }

    pub(super) fn prop_offers(&self, valued: bool) -> Vec<Offer> {
        let offers = self.props.iter().map(|(name, takes)| {
            let alone = valued || *takes == Takes::Flag;
            let written = format!("{name}=\"${{1}}\"");
            Offer::build()
                .name(name.clone())
                .sort(Sort::Property)
                .shape(takes.shape(name))
                .snippet(if alone { name.clone() } else { written })
                .about(self.prop_about(name))
                .done()
        });
        offers.collect()
    }
}

impl Takes {
    pub(super) fn shape(&self, name: &str) -> String {
        match self {
            Takes::Flag => name.to_string(),
            Takes::Text(says) => format!("{name}: {says}"),
            Takes::Choice(words) => format!("{name}: \"{}\"", words.join("\" | \"")),
        }
    }
}
