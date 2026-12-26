//! The diagram as data: cards (JSON Canvas nodes), arrows (edges) and the
//! document around them. Every key a file carries that this crate does not
//! know stays on its card, arrow or document, so a file Obsidian or one of
//! its plugins wrote survives a round trip.

use alloc::rc::Rc;
use alloc::{string::String, vec::Vec};
use serde_json::{Map, Value};

/// The four kinds of card JSON Canvas 1.0 has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Text,
    File,
    Link,
    Group,
}

impl Kind {
    pub(crate) fn parse(name: &str) -> Option<Kind> {
        match name {
            "text" => Some(Kind::Text),
            "file" => Some(Kind::File),
            "link" => Some(Kind::Link),
            "group" => Some(Kind::Group),
            _ => None,
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Kind::Text => "text",
            Kind::File => "file",
            Kind::Link => "link",
            Kind::Group => "group",
        }
    }

    /// The size a new card of this kind starts at.
    pub(crate) fn first_size(self) -> (f64, f64) {
        match self {
            Kind::Group | Kind::File => (400.0, 300.0),
            Kind::Link => (400.0, 240.0),
            Kind::Text => (250.0, 60.0),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Node {
    pub id: String,
    pub kind: Kind,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub color: Option<String>,
    pub text: Option<String>,
    pub file: Option<String>,
    pub subpath: Option<String>,
    pub url: Option<String>,
    pub label: Option<String>,
    pub background: Option<String>,
    pub background_style: Option<String>,
    /// Advanced Canvas's `styleAttributes`.
    pub style: Map<String, Value>,
    /// The `losos` key's own entries (`device`, `machine`).
    pub losos: Map<String, Value>,
    /// Keys this crate does not know, kept for the way out.
    pub extra: Map<String, Value>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Edge {
    pub id: String,
    pub from_node: String,
    pub from_side: Option<String>,
    pub from_end: Option<String>,
    pub to_node: String,
    pub to_side: Option<String>,
    pub to_end: Option<String>,
    pub color: Option<String>,
    pub label: Option<String>,
    pub style: Map<String, Value>,
    pub losos: Map<String, Value>,
    pub extra: Map<String, Value>,
}

/// A clone shares every card, every arrow and `extra` until one of them is
/// changed, so the undo history does not copy what an edit left alone.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Canvas {
    pub nodes: Vec<Rc<Node>>,
    pub edges: Vec<Rc<Edge>>,
    /// Top-level keys besides `nodes` and `edges`.
    pub extra: Rc<Map<String, Value>>,
}

impl Node {
    pub(crate) fn blank(id: String, kind: Kind, at: (f64, f64), size: (f64, f64)) -> Node {
        Node {
            id,
            kind,
            x: at.0,
            y: at.1,
            width: size.0,
            height: size.1,
            color: None,
            text: (kind == Kind::Text).then(String::new),
            file: None,
            subpath: None,
            url: None,
            label: None,
            background: None,
            background_style: None,
            style: Map::new(),
            losos: Map::new(),
            extra: Map::new(),
        }
    }
    pub(crate) fn right(&self) -> f64 {
        self.x + self.width
    }
    pub(crate) fn bottom(&self) -> f64 {
        self.y + self.height
    }
    pub(crate) fn center(&self) -> (f64, f64) {
        (self.x + self.width / 2.0, self.y + self.height / 2.0)
    }
    /// Lies wholly inside `g`, the way Obsidian decides what a group carries.
    pub(crate) fn inside(&self, g: &Node) -> bool {
        self.id != g.id
            && self.x >= g.x
            && self.y >= g.y
            && self.right() <= g.right()
            && self.bottom() <= g.bottom()
    }
}

impl Edge {
    pub(crate) fn between(id: String, from: &str, to: &str) -> Edge {
        Edge {
            id,
            from_node: from.into(),
            from_side: None,
            from_end: None,
            to_node: to.into(),
            to_side: None,
            to_end: None,
            color: None,
            label: None,
            style: Map::new(),
            losos: Map::new(),
            extra: Map::new(),
        }
    }
}

impl Canvas {
    pub(crate) fn node(&self, id: &str) -> Option<&Node> {
        self.nodes.iter().find(|n| n.id == id).map(Rc::as_ref)
    }
    pub(crate) fn node_mut(&mut self, id: &str) -> Option<&mut Node> {
        self.nodes.iter_mut().find(|n| n.id == id).map(Rc::make_mut)
    }
    pub(crate) fn edge(&self, id: &str) -> Option<&Edge> {
        self.edges.iter().find(|e| e.id == id).map(Rc::as_ref)
    }
    pub(crate) fn edge_mut(&mut self, id: &str) -> Option<&mut Edge> {
        self.edges.iter_mut().find(|e| e.id == id).map(Rc::make_mut)
    }
    pub(crate) fn has_id(&self, id: &str) -> bool {
        self.nodes.iter().any(|n| n.id == id) || self.edges.iter().any(|e| e.id == id)
    }
    /// The nodes whose ids are in `ids`, in drawing order.
    pub(crate) fn picked(&self, ids: &[String]) -> Vec<&Node> {
        self.nodes
            .iter()
            .filter(|n| ids.contains(&n.id))
            .map(Rc::as_ref)
            .collect()
    }
    /// Drops every arrow whose card at either end is gone.
    pub(crate) fn drop_loose_edges(&mut self) {
        let ids: Vec<String> = self.nodes.iter().map(|n| n.id.clone()).collect();
        self.edges
            .retain(|e| ids.contains(&e.from_node) && ids.contains(&e.to_node));
    }
}
