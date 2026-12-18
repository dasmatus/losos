//! The three kinds of numbered item and the words each is called by.

use markdown::mdast::Node;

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
            [n] if crate::render::Writer::jsx_name(n) == Some("Table") => Kind::Table,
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

    pub(super) fn slot(self) -> usize {
        match self {
            Kind::Figure => 0,
            Kind::Table => 1,
            Kind::Listing => 2,
        }
    }
}
