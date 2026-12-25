//! Fragments: a piece of a canvas that goes in as a whole (opening a file,
//! a paste, a template), and the copy that makes one.

use crate::diagram::Diagram;
use crate::fail::Fail;
use crate::file::Parsed;
use crate::model::{Edge, Node};
use crate::style::Limit;
use crate::templates::Template;
use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde_json::{json, Value};

/// What reading a fragment placed, and how much it left out.
#[derive(losos_fields::Fields)]
#[fields(get(skipped))]
pub(crate) struct Placed {
    nodes: Vec<String>,
    edges: Vec<String>,
    skipped: usize,
}

impl Diagram {
    /// Reads `doc` into the canvas. `fresh`: every id new and the fragment
    /// moved so its top-left corner is at `at` (a paste, a template); else
    /// ids kept as written (opening a file).
    pub(crate) fn read_fragment(&mut self, doc: &Parsed, fresh: bool, at: (f64, f64)) -> Placed {
        let mut skipped = 0;
        let mut seen: BTreeMap<String, String> = BTreeMap::new();
        let mut nodes: Vec<Node> = Vec::new();
        for v in doc.nodes() {
            match Node::read(v) {
                Some(n) if !seen.contains_key(n.id()) => {
                    seen.insert(n.id().clone(), String::new());
                    nodes.push(n);
                }
                _ => skipped += 1,
            }
        }
        let room = Limit::Nodes
            .get()
            .saturating_sub(self.canvas().nodes().len());
        if nodes.len() > room {
            skipped += nodes.len() - room;
            nodes.truncate(room);
        }
        let refs: Vec<&Node> = nodes.iter().collect();
        let shift = match crate::bounds::Bounds::of(&refs) {
            Some(b) if fresh => (at.0 - b.left(), at.1 - b.top()),
            _ => (0.0, 0.0),
        };
        let mut placed = Placed {
            nodes: Vec::new(),
            edges: Vec::new(),
            skipped: 0,
        };
        for mut n in nodes {
            let old = n.id().clone();
            if fresh || self.canvas().has_id(n.id()) {
                n.set_id(self.next_id());
            }
            n.set_x((n.x() + shift.0).round());
            n.set_y((n.y() + shift.1).round());
            seen.insert(old, n.id().clone());
            placed.nodes.push(n.id().clone());
            self.canvas_mut().nodes_mut().push(n.into());
        }
        for v in doc.edges() {
            let read = Edge::read(v).filter(|_| self.canvas().edges().len() < Limit::Edges.get());
            let ends = read.and_then(|e| {
                let from = seen.get(e.from_node()).filter(|s| !s.is_empty())?.clone();
                let to = seen.get(e.to_node()).filter(|s| !s.is_empty())?.clone();
                Some((e, from, to))
            });
            let Some((mut e, from, to)) = ends else {
                skipped += 1;
                continue;
            };
            e.set_from_node(from);
            e.set_to_node(to);
            if fresh || self.canvas().has_id(e.id()) {
                e.set_id(self.next_id());
            }
            placed.edges.push(e.id().clone());
            self.canvas_mut().edges_mut().push(e.into());
        }
        placed.skipped = skipped;
        placed
    }

    /// A paste or a template: fresh ids, its corner at `at`.
    fn insert(&mut self, doc: &Parsed, at: (f64, f64)) -> Result<Value, Fail> {
        if !at.0.is_finite() || !at.1.is_finite() {
            return Err(Fail::NeedsPlace);
        }
        self.checkpoint(None);
        let p = self.read_fragment(doc, true, at);
        if p.nodes.is_empty() {
            self.roll_back();
            return Err(Fail::NothingToPaste);
        }
        Ok(json!({ "nodes": p.nodes, "edges": p.edges, "skipped": p.skipped }))
    }

    /// The cards `ids` and the arrows between them, as a canvas document.
    pub(crate) fn copy(&self, ids: &[String]) -> Result<Value, Fail> {
        let nodes: Vec<Value> = self.canvas().picked(ids).iter().map(|n| n.json()).collect();
        if nodes.is_empty() {
            return Err(Fail::NothingToCopy);
        }
        let edges: Vec<Value> = self
            .canvas()
            .edges()
            .iter()
            .filter(|e| ids.contains(e.from_node()) && ids.contains(e.to_node()))
            .map(|edge| edge.json())
            .collect();
        Ok(json!({ "text": json!({ "nodes": nodes, "edges": edges }).to_string() }))
    }

    /// A canvas fragment with its top-left corner at `at`.
    pub(crate) fn paste(&mut self, text: &str, at: (f64, f64)) -> Result<Value, Fail> {
        let doc = Parsed::from_text(text)?;
        self.insert(&doc, at)
    }

    /// A template in `lang` (en, sk, de), centred on `at`.
    pub(crate) fn insert_template(
        &mut self,
        key: &str,
        lang: &str,
        at: (f64, f64),
    ) -> Result<Value, Fail> {
        let doc = Template::parse(key).ok_or(Fail::NoSuchTemplate)?.doc(lang);
        let (w, h) = doc.size();
        self.insert(&doc, ((at.0 - w / 2.0).round(), (at.1 - h / 2.0).round()))
    }
}
