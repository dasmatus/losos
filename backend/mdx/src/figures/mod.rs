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
mod write;

/// What a numbered item is: it decides the word before the number and
/// which count the number comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Figure,
    Table,
    Listing,
}

impl Kind {
    /// The kind a `kind` prop names.
    pub(crate) fn named(word: &str) -> Option<Kind> {
        match word {
            "figure" => Some(Kind::Figure),
            "table" => Some(Kind::Table),
            "listing" => Some(Kind::Listing),
            _ => None,
        }
    }

    /// A `<Figure>` with no `kind` of its own: a table or a code block
    /// alone inside makes it one of those, anything else is a figure.
    pub(crate) fn guessed(node: &Node) -> Kind {
        let body: Vec<&Node> = node
            .children()
            .map(|c| c.iter().filter(|n| !Self::blank(n)).collect())
            .unwrap_or_default();
        match body.as_slice() {
            [Node::Table(_)] => Kind::Table,
            [n] if crate::render::jsx_name(n) == Some("Table") => Kind::Table,
            [Node::Code(_)] => Kind::Listing,
            _ => Kind::Figure,
        }
    }

    fn blank(node: &Node) -> bool {
        matches!(node, Node::Text(t) if t.value.trim().is_empty())
    }

    /// The name in classes, ids and `data-kind`.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Kind::Figure => "figure",
            Kind::Table => "table",
            Kind::Listing => "listing",
        }
    }

    /// The word before the number, in the document's language.
    pub(crate) fn word(self, lang: &str) -> &'static str {
        match (self, lang) {
            (Kind::Figure, "sk") => "Obr.",
            (Kind::Figure, "de") => "Abbildung",
            (Kind::Figure, _) => "Figure",
            (Kind::Table, "sk") => "Tabuľka",
            (Kind::Table, "de") => "Tabelle",
            (Kind::Table, _) => "Table",
            (Kind::Listing, "sk") => "Výpis",
            (Kind::Listing, _) => "Listing",
        }
    }

    /// Whether the caption is written above the item: a table's and a
    /// listing's are, a picture's goes under it.
    pub(crate) fn caption_first(self) -> bool {
        self != Kind::Figure
    }

    fn slot(self) -> usize {
        match self {
            Kind::Figure => 0,
            Kind::Table => 1,
            Kind::Listing => 2,
        }
    }
}

/// One numbered item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Entry {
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
    pub(crate) fn label(&self, lang: &str) -> String {
        format!("{} {}", self.kind.word(lang), self.number)
    }
}

/// Every numbered item in a document, by where it starts in the source.
#[derive(Debug, Default)]
pub(crate) struct Numbering {
    by_offset: BTreeMap<usize, Entry>,
    counts: [usize; 3],
    ids: HashSet<String>,
}

impl Numbering {
    /// Counts the numbered items of a whole document.
    pub(crate) fn count(tree: &Node) -> Numbering {
        let mut numbering = Numbering::default();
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
                format!("{}-{number}", kind.name())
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
    pub(crate) fn at(&self, node: &Node) -> Option<&Entry> {
        self.by_offset.get(&node.position()?.start.offset)
    }

    /// The entry an id names: the one it was given, or the one its author
    /// asked for when that is how a reference spells it.
    pub(crate) fn find(&self, id: &str) -> Option<&Entry> {
        let wanted = slug(id);
        self.by_offset.values().find(|e| e.id == wanted)
    }

    /// Every entry of one kind, in reading order.
    pub(crate) fn of_kind(&self, kind: Kind) -> impl Iterator<Item = &Entry> {
        self.by_offset.values().filter(move |e| e.kind == kind)
    }
}
