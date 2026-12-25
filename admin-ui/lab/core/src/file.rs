//! The canvas as a file: JSON Canvas in and out. Reading is lenient where
//! Obsidian is (a card with no colour, an arrow with no sides) and strict
//! where a value would mean nothing (a card with no place or size is left
//! out and counted). Whatever a card or an arrow carries that this editor
//! does not know stays on it.

use crate::fail::Fail;
use crate::model::{Edge, Kind, Node};
use crate::style::{Color, End, Limit, Side};
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde_json::{Map, Value};

/// A parsed document: its cards and arrows as JSON, before any is checked.
#[derive(losos_fields::Fields)]
#[fields(get, edit, take(extra), build)]
pub(crate) struct Parsed {
    nodes: Vec<Value>,
    edges: Vec<Value>,
    extra: Map<String, Value>,
}

impl Parsed {
    /// An object whose `nodes` and `edges`, where present, are arrays (an
    /// empty `{}` is a canvas).
    pub(crate) fn from_value(doc: Value) -> Option<Parsed> {
        let Value::Object(mut extra) = doc else {
            return None;
        };
        let mut list = |key: &str| match extra.shift_remove(key) {
            None => Some(Vec::new()),
            Some(Value::Array(items)) => Some(items),
            Some(_) => None,
        };
        let (nodes, edges) = (list("nodes")?, list("edges")?);
        Some(Parsed {
            nodes,
            edges,
            extra,
        })
    }

    pub(crate) fn from_text(text: &str) -> Result<Parsed, Fail> {
        if text.len() > Limit::FileBytes.get() {
            return Err(Fail::TooBig);
        }
        let v: Value = serde_json::from_str(text).map_err(|_| Fail::NotACanvas)?;
        Parsed::from_value(v).ok_or(Fail::NotACanvas)
    }

    /// The width and height its readable cards span.
    pub(crate) fn size(&self) -> (f64, f64) {
        let nodes: Vec<Node> = self.nodes.iter().filter_map(Node::read).collect();
        let refs: Vec<&Node> = nodes.iter().collect();
        crate::bounds::Bounds::of(&refs)
            .map_or((0.0, 0.0), |b| (b.right() - b.left(), b.bottom() - b.top()))
    }
}

/// The keys JSON Canvas names, which `extra` never holds.
struct Keys;

impl Keys {
    fn node(k: &str) -> bool {
        matches!(
            k,
            "id" | "type"
                | "x"
                | "y"
                | "width"
                | "height"
                | "color"
                | "text"
                | "file"
                | "subpath"
                | "url"
                | "label"
                | "background"
                | "backgroundStyle"
                | "styleAttributes"
                | "losos"
        )
    }
    fn edge(k: &str) -> bool {
        matches!(
            k,
            "id" | "fromNode"
                | "fromSide"
                | "fromEnd"
                | "toNode"
                | "toSide"
                | "toEnd"
                | "color"
                | "label"
                | "styleAttributes"
                | "losos"
        )
    }
}

/// Reading fields off a JSON object.
struct Field<'a>(&'a Map<String, Value>);

impl Field<'_> {
    fn text(&self, k: &str) -> Option<String> {
        self.0.get(k).and_then(Value::as_str).map(str::to_string)
    }
    fn num(&self, k: &str) -> Option<f64> {
        self.0.get(k)?.as_f64().filter(|f| f.is_finite())
    }
    fn object(&self, k: &str) -> Map<String, Value> {
        match self.0.get(k) {
            Some(Value::Object(m)) => m.clone(),
            _ => Map::new(),
        }
    }
    fn id(&self) -> Option<String> {
        self.text("id").filter(|s| !s.is_empty() && s.len() <= 200)
    }
}

impl Node {
    /// One card from a file; `None` (left out) without id, kind, place or size.
    pub(crate) fn read(v: &Value) -> Option<Node> {
        let m = v.as_object()?;
        let f = Field(m);
        let kind = Kind::parse(&f.text("type")?)?;
        let at = (f.num("x")?.clamp(-1e7, 1e7), f.num("y")?.clamp(-1e7, 1e7));
        let size = (
            f.num("width")?.clamp(1.0, 1e6),
            f.num("height")?.clamp(1.0, 1e6),
        );
        let mut n = Node::blank(f.id()?, kind, at, size);
        n.set_color(f.text("color").filter(|c| Color::valid(c)));
        if let Some(text) = f.text("text") {
            n.set_text(Some(text));
        }
        n.set_file(f.text("file"));
        n.set_subpath(f.text("subpath"));
        n.set_url(f.text("url"));
        n.set_label(f.text("label"));
        n.set_background(f.text("background"));
        n.set_background_style(f.text("backgroundStyle"));
        n.set_style(f.object("styleAttributes"));
        n.set_losos(f.object("losos"));
        n.set_extra(
            m.iter()
                .filter(|(k, _)| !Keys::node(k))
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
        );
        Some(n)
    }
}

impl Edge {
    pub(crate) fn read(v: &Value) -> Option<Edge> {
        let m = v.as_object()?;
        let f = Field(m);
        let mut e = Edge::between(f.id()?, &f.text("fromNode")?, &f.text("toNode")?);
        let side = |k: &str| f.text(k).filter(|s| Side::parse(s).is_some());
        let end = |k: &str| f.text(k).filter(|s| End::valid(s));
        e.set_from_side(side("fromSide"));
        e.set_to_side(side("toSide"));
        e.set_from_end(end("fromEnd"));
        e.set_to_end(end("toEnd"));
        e.set_color(f.text("color").filter(|c| Color::valid(c)));
        e.set_label(f.text("label"));
        e.set_style(f.object("styleAttributes"));
        e.set_losos(f.object("losos"));
        e.set_extra(
            m.iter()
                .filter(|(k, _)| !Keys::edge(k))
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
        );
        Some(e)
    }
}
