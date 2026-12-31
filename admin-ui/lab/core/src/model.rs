//! The diagram as data: cards (JSON Canvas nodes), arrows (edges) and the
//! document around them. Every key a file carries that this crate does not
//! know stays on its card, arrow or document.

mod node;
mod unread;

use alloc::rc::Rc;
use alloc::{string::String, vec::Vec};
use serde_json::{Map, Value};
pub(crate) use unread::Unread;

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

#[derive(Clone, Debug, PartialEq, losos_fields::Fields)]
#[fields(
    get(
        id,
        x,
        y,
        width,
        height,
        color,
        text,
        file,
        subpath,
        url,
        label,
        background,
        background_style,
        style,
        losos,
        extra
    ),
    copy(kind),
    set(
        id,
        x,
        y,
        width,
        height,
        color,
        text,
        file,
        subpath,
        url,
        label,
        background,
        background_style,
        style,
        losos,
        extra
    ),
    edit(x, y, color, text, file, subpath, url, label, background, style, losos)
)]
pub(crate) struct Node {
    id: String,
    kind: Kind,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    color: Option<String>,
    text: Option<String>,
    file: Option<String>,
    subpath: Option<String>,
    url: Option<String>,
    label: Option<String>,
    background: Option<String>,
    background_style: Option<String>,
    /// Advanced Canvas's `styleAttributes`.
    style: Map<String, Value>,
    /// The `losos` key's own entries (`device`, `machine`).
    losos: Map<String, Value>,
    /// Keys this crate does not know, kept for the way out.
    extra: Map<String, Value>,
}

#[derive(Clone, Debug, PartialEq, losos_fields::Fields)]
#[fields(
    get,
    set,
    edit(
        from_node, from_side, from_end, to_node, to_side, to_end, color, style, losos
    )
)]
pub(crate) struct Edge {
    id: String,
    from_node: String,
    from_side: Option<String>,
    from_end: Option<String>,
    to_node: String,
    to_side: Option<String>,
    to_end: Option<String>,
    color: Option<String>,
    label: Option<String>,
    style: Map<String, Value>,
    losos: Map<String, Value>,
    extra: Map<String, Value>,
}

/// A clone shares every card, every arrow and `extra` until one of them is
/// changed, so the undo history does not copy what an edit left alone.
#[derive(Clone, Debug, Default, PartialEq, losos_fields::Fields)]
#[fields(get, set(nodes, extra, unread), edit(nodes, edges), with(extra))]
pub(crate) struct Canvas {
    nodes: Vec<Rc<Node>>,
    edges: Vec<Rc<Edge>>,
    /// Top-level keys besides `nodes` and `edges`.
    extra: Rc<Map<String, Value>>,
    unread: Rc<Unread>,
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
