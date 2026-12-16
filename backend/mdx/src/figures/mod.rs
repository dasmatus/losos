//! Numbered figures, tables and listings. Each one with a caption takes the
//! next number of its kind, in reading order; `<Ref to>` names it by that
//! number and `<ListOfFigures>` lists every one of a kind. The numbers are
//! counted before anything is written, so a reference may come first.

use crate::render::{plain_text, slug, Writer};
use markdown::mdast::Node;
use std::collections::{BTreeMap, HashSet};

mod chart;
mod chart_data;
mod chart_marks;
#[cfg(test)]
mod chart_tests;
mod kind;
mod write;

pub use kind::Kind;

/// One numbered item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub kind: Kind,
    pub number: usize,
    pub caption: String,
    /// The `id` it carries: the author's, made plain, or `figure-3`.
    pub id: String,
    /// The id the author asked for and did not get, because an earlier
    /// item has it.
    pub taken: Option<String>,
}

impl Entry {
    /// `Figure 3`, in the document's language.
    pub fn label(&self, lang: &str) -> String {
        format!("{} {}", self.kind.word(lang), self.number)
    }
}

/// Every numbered item in a document, by where it starts in the source.
#[derive(Debug, Default)]
pub struct Numbering {
    by_offset: BTreeMap<usize, Entry>,
    counts: [usize; 3],
    ids: HashSet<String>,
    /// Every id an author wrote, so a made-up one never takes it.
    asked: HashSet<String>,
}

impl Numbering {
    /// Counts the numbered items of a whole document.
    pub fn count(tree: &Node) -> Numbering {
        let mut numbering = Numbering::default();
        numbering.ask(tree);
        numbering.visit(tree);
        numbering
    }

    fn visit(&mut self, node: &Node) {
        if let Some((kind, caption, asked)) = Self::numbered(node) {
            let offset = node.position().map_or(0, |p| p.start.offset);
            self.counts[kind.slot()] += 1;
            let number = self.counts[kind.slot()];
            let wanted = slug(&asked);
            let free = !wanted.is_empty() && self.ids.insert(wanted.clone());
            let id = if free {
                wanted
            } else {
                self.unused(kind, number)
            };
            let taken = (!free && !asked.is_empty()).then_some(asked);
            self.ids.insert(id.clone());
            let entry = Entry {
                kind,
                number,
                caption,
                id,
                taken,
            };
            self.by_offset.insert(offset, entry);
        }
        for child in node.children().into_iter().flatten() {
            self.visit(child);
        }
    }

    fn ask(&mut self, node: &Node) {
        if let Some((_, _, asked)) = Self::numbered(node) {
            self.asked.insert(slug(&asked));
        }
        for child in node.children().into_iter().flatten() {
            self.ask(child);
        }
    }

    /// `figure-3`, or `figure-3-2` and on when an author's id has it.
    fn unused(&self, kind: Kind, number: usize) -> String {
        let base = format!("{}-{number}", kind.name());
        let taken = |id: &String| self.ids.contains(id) || self.asked.contains(id);
        (1..)
            .map(|n| {
                if n == 1 {
                    base.clone()
                } else {
                    format!("{base}-{n}")
                }
            })
            .find(|id| !taken(id))
            .unwrap_or(base)
    }

    /// Every id given out, for headings to keep clear of.
    pub fn ids(&self) -> impl Iterator<Item = &str> {
        self.ids.iter().map(String::as_str)
    }

    /// The kind, caption and asked-for id of an element that takes a
    /// number: a `<Figure>` or `<Table>` with a caption, a `<Chart>` with
    /// a title.
    fn numbered(node: &Node) -> Option<(Kind, String, String)> {
        let prop = |name: &str| Writer::attr(node, name).unwrap_or_default();
        let (kind, caption) = match crate::render::jsx_name(node)? {
            "Figure" => {
                let kind = Kind::named(&prop("kind")).unwrap_or_else(|| Kind::guessed(node));
                let has_src = Writer::attr(node, "src").is_some();
                let caption = match Writer::attr(node, "caption") {
                    Some(c) => c,
                    None if has_src => plain_text(node).trim().to_string(),
                    None => String::new(),
                };
                (if has_src { Kind::Figure } else { kind }, caption)
            }
            "Table" => (Kind::Table, prop("caption")),
            "Chart" => (Kind::Figure, prop("title")),
            _ => return None,
        };
        (!caption.trim().is_empty()).then(|| (kind, caption, prop("id")))
    }

    /// The entry for an element, if it takes a number.
    pub fn at(&self, node: &Node) -> Option<&Entry> {
        self.by_offset.get(&node.position()?.start.offset)
    }

    /// The entry an id names: the one it was given, or the one its author
    /// asked for when that is how a reference spells it.
    pub fn find(&self, id: &str) -> Option<&Entry> {
        let wanted = slug(id);
        self.by_offset.values().find(|e| e.id == wanted)
    }

    /// Every entry of one kind, in reading order.
    pub fn of_kind(&self, kind: Kind) -> impl Iterator<Item = &Entry> {
        self.by_offset.values().filter(move |e| e.kind == kind)
    }
}
