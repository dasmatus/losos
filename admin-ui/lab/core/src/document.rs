//! The diagram as a whole: a new one, opening and saving a file, the copy
//! the browser keeps, undo and redo, and the snapshot the page draws.

use crate::diagram::{Diagram, Text};
use crate::fail::Fail;
use crate::file::Parsed;
use crate::model::Canvas;
use crate::style::Limit;
use serde_json::{json, Map, Value};

impl Diagram {
    /// A fresh, empty diagram with no name.
    pub(crate) fn start_new(&mut self) {
        self.canvas = Canvas::default();
        self.history.clear();
        self.name.clear();
        self.dirty = false;
    }

    /// Replaces the diagram with a file's; `label` names it when the file
    /// does not. Answers how many cards or arrows were left out.
    pub(crate) fn open(&mut self, text: &str, label: &str) -> Result<Value, Fail> {
        let mut doc = Parsed::from_text(text)?;
        self.start_new();
        self.name = Text::cut(label.trim_end_matches(".canvas"), Limit::NameChars.get());
        self.adopt_name(&mut doc.extra);
        let placed = self.read_fragment(&doc, false, (0.0, 0.0));
        self.canvas.extra = doc.extra;
        Ok(json!({ "name": self.name, "skipped": placed.skipped }))
    }

    /// The whole diagram as a JSON Canvas document.
    pub(crate) fn document(&self) -> Value {
        let mut m = self.canvas.extra.clone();
        m.insert(
            "nodes".into(),
            self.canvas
                .nodes
                .iter()
                .map(crate::model::Node::json)
                .collect(),
        );
        m.insert(
            "edges".into(),
            self.canvas
                .edges
                .iter()
                .map(crate::model::Edge::json)
                .collect(),
        );
        if !self.name.is_empty() {
            // Obsidian ignores it; the picker shows it for the last diagram.
            let mut losos = m
                .get("losos")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            losos.insert("name".into(), self.name.clone().into());
            m.insert("losos".into(), Value::Object(losos));
        }
        Value::Object(m)
    }

    /// `{name, filename, text}`: the file to download or save.
    pub(crate) fn export(&self) -> Value {
        let name = if self.name.is_empty() {
            "diagram"
        } else {
            &self.name
        };
        let stem: String = name
            .chars()
            .map(|c| {
                if c.is_alphanumeric() || c == '-' || c == '_' {
                    c
                } else {
                    '-'
                }
            })
            .collect();
        let text = serde_json::to_string_pretty(&self.document()).unwrap_or_default() + "\n";
        json!({ "name": self.name, "filename": format!("{}.canvas", stem.trim_matches('-')), "text": text })
    }

    /// The document to keep in the browser, when anything changed.
    pub(crate) fn take_last(&mut self) -> Option<String> {
        if !self.dirty {
            return None;
        }
        self.dirty = false;
        Some(self.document().to_string())
    }

    /// The name a kept document has, for the picker.
    pub(crate) fn peek(text: &str) -> Result<Value, Fail> {
        let mut doc = Parsed::from_text(text)?;
        let mut probe = Diagram::new(0);
        probe.adopt_name(&mut doc.extra);
        Ok(json!({ "name": probe.name }))
    }

    pub(crate) fn undo(&mut self) -> Result<Value, Fail> {
        let prev = self.history.back(&self.canvas).ok_or(Fail::NothingToUndo)?;
        self.canvas = prev;
        self.dirty = true;
        Ok(json!({ "ok": true }))
    }

    pub(crate) fn redo(&mut self) -> Result<Value, Fail> {
        let next = self
            .history
            .forward(&self.canvas)
            .ok_or(Fail::NothingToRedo)?;
        self.canvas = next;
        self.dirty = true;
        Ok(json!({ "ok": true }))
    }

    /// The canvas as the page draws it: every card and arrow as the file
    /// has it, plus each arrow's path, label spot, sides and arrowheads.
    pub(crate) fn snapshot(&self) -> Value {
        let nodes: Vec<Value> = self
            .canvas
            .nodes
            .iter()
            .map(crate::model::Node::json)
            .collect();
        let edges: Vec<Value> = self
            .canvas
            .edges
            .iter()
            .filter_map(|e| {
                let route = e.route(
                    self.canvas.node(&e.from_node)?,
                    self.canvas.node(&e.to_node)?,
                );
                let mut v = e.json();
                let heads: Vec<Value> = route
                    .heads
                    .iter()
                    .map(|h| json!({ "x": h.x, "y": h.y, "angle": h.angle, "end": h.end }))
                    .collect();
                v["path"] = route.path.into();
                v["labelAt"] = json!([route.label.0, route.label.1]);
                v["heads"] = Value::Array(heads);
                v["sides"] = json!([route.from_side, route.to_side]);
                Some(v)
            })
            .collect();
        let mut m = Map::new();
        m.insert("nodes".into(), Value::Array(nodes));
        m.insert("edges".into(), Value::Array(edges));
        m.insert("canUndo".into(), self.history.can_undo().into());
        m.insert("canRedo".into(), self.history.can_redo().into());
        m.insert("name".into(), self.shown_name().into());
        Value::Object(m)
    }
}
