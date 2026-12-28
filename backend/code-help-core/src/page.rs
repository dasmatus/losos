//! A page's MDX: its own blocks, and the elements every document has.

use alloc::{
    collections::BTreeMap,
    string::{String, ToString},
    vec::Vec,
};

use losos_editor_core::{Hover, Offers, Sort};
use losos_mdx::page::{BlockProp, PageSpec};
use losos_mdx::Prop;

use crate::answer::Within;
use crate::reader::{Dialect, Reader};
use crate::token::{Shape, Token, Zone};

mod file;
mod known;
mod write;

pub use file::PageFile;

#[derive(Debug)]
pub(crate) struct PageHelp<'a> {
    reader: Reader<'a>,
    within: Within<'a>,
    page: Option<PageSpec>,
}

/// What may be placed on a page.
#[derive(Debug)]
struct Part {
    name: String,
    about: String,
    /// Each prop, and the words it takes when it takes only some.
    props: BTreeMap<String, Takes>,
    needed: Vec<String>,
    /// Whether it has something between two tags.
    holds: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Takes {
    Flag,
    Text(&'static str),
    Choice(Vec<String>),
}

impl<'a> PageHelp<'a> {
    pub(crate) fn new(text: &'a str, id: &str, within: Within<'a>) -> PageHelp<'a> {
        PageHelp {
            reader: Reader::new(text, Dialect::Mdx),
            within,
            page: Self::spec(id),
        }
    }

    pub(crate) fn offers(&self, at: usize) -> Option<Offers> {
        if self.reader.quiet(at) {
            return None;
        }
        let index = self.reader.touching(at);
        let token = index.and_then(|index| self.reader.token(index));
        if self.reader.zone_at(at.saturating_sub(1)) == Zone::Prose
            && !token.is_some_and(|token| token.is('<'))
        {
            return self.at_line_start(at);
        }
        let (index, from) = match (index, token) {
            (Some(index), Some(token)) => match token.shape() {
                Shape::Text { closed } if at < token.to() || !closed => {
                    return self.in_value(index, at);
                }
                Shape::Word => (index, token.from()),
                _ => (index + 1, at),
            },
            _ => (self.reader.before(at), at),
        };
        let last = self.reader.token(index.checked_sub(1)?)?;
        if last.is('<') {
            let parts = self.parts();
            let offers = parts.iter().map(|part| part.offer(false)).collect();
            return self.within.offers(from, at, offers);
        }
        if last.is('=') || last.is('/') || last.is('>') || last.to() == from {
            return None;
        }
        let part = self.part_around(index)?;
        let rest = self.reader.text().get(at..).unwrap_or_default();
        let offers = part.prop_offers(rest.starts_with('='));
        self.within.offers(from, at, offers)
    }

    /// A block by its name alone, where a line starts.
    fn at_line_start(&self, at: usize) -> Option<Offers> {
        let before = self.reader.text().get(..at)?;
        let line = before.rfind('\n').map_or(0, |end| end + 1);
        let typed = before.get(line..)?;
        let from = at - typed.trim_start().len();
        let word = typed.trim_start();
        let named = word.starts_with(|letter: char| letter.is_ascii_uppercase())
            && word.chars().all(|letter| letter.is_ascii_alphanumeric());
        if !named && !word.is_empty() {
            return None;
        }
        let parts = self.parts();
        let blocks = parts.iter().filter(|part| !part.is_plain());
        let offers = blocks.map(|part| part.offer(true)).collect();
        self.within.offers(from, at, offers)
    }

    fn in_value(&self, index: usize, at: usize) -> Option<Offers> {
        let token = self.reader.token(index)?;
        let prop = self.reader.token(index.checked_sub(2)?)?;
        let part = self.part_around(index)?;
        let Takes::Choice(words) = part.props.get(prop.text())? else {
            return None;
        };
        let offers = Within::texts(words, Sort::Value, |_| None);
        self.within.offers(token.from() + 1, at, offers)
    }

    /// What the tag around a piece places.
    fn part_around(&self, index: usize) -> Option<Part> {
        let open = (0..index)
            .rev()
            .find(|at| self.reader.token(*at).is_some_and(|token| token.is('<')))?;
        self.named(self.reader.token(open + 1)?)
    }

    fn named(&self, token: Token<'_>) -> Option<Part> {
        let mut parts = self.parts().into_iter();
        parts.find(|part| part.name == token.text())
    }

    pub(crate) fn hover(&self, at: usize) -> Option<Hover> {
        let next = self.reader.before(at + 1).checked_sub(1)?;
        let token = self.reader.token(next)?;
        let word = token.shape() == Shape::Word && token.zone() == Zone::Tag;
        if !word || at > token.to() || self.reader.quiet(at) {
            return None;
        }
        let range = self.within.range(&(token.from()..token.to()));
        let before = self.reader.token(next.checked_sub(1)?)?;
        if before.is('<') || before.is('/') {
            let part = self.named(token)?;
            return Some(Hover::new(range, part.shape(), Some(part.about)));
        }
        let part = self.part_around(next)?;
        let takes = part.props.get(token.text())?;
        let about = part.prop_about(token.text());
        Some(Hover::new(range, takes.shape(token.text()), about))
    }
}

impl Takes {
    fn block(kind: &BlockProp) -> Takes {
        match kind {
            BlockProp::Text => Takes::Text("text"),
            BlockProp::Choice { values } => Takes::Choice(values.clone()),
            BlockProp::Number => Takes::Text("number"),
            BlockProp::Flag => Takes::Flag,
            BlockProp::Url => Takes::Text("url"),
        }
    }

    fn element(kind: Prop) -> Takes {
        match kind {
            Prop::Text => Takes::Text("text"),
            Prop::Choice(words) => Takes::Choice(words.iter().map(ToString::to_string).collect()),
            Prop::Url => Takes::Text("url"),
            Prop::File => Takes::Text("file"),
            Prop::Flag => Takes::Flag,
            Prop::Number => Takes::Text("number"),
            Prop::Date => Takes::Text("YYYY-MM-DD"),
        }
    }
}
