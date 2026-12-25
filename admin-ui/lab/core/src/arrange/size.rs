//! Resizing a card and deleting cards.

use crate::diagram::Diagram;
use crate::fail::Fail;
use alloc::string::String;
use alloc::vec::Vec;
use serde_json::{json, Value};

impl Diagram {
    /// One card's new box `[x, y, width, height]`, from a resize handle.
    pub(crate) fn resize(&mut self, id: &str, rect: [f64; 4], gesture: u64) -> Result<Value, Fail> {
        if rect.iter().any(|f| !f.is_finite()) {
            return Err(Fail::NeedsSize);
        }
        if self.canvas().node(id).is_none() {
            return Err(Fail::NoSuchCard);
        }
        self.checkpoint(Some(gesture));
        if let Some(n) = self.canvas_mut().node_mut(id) {
            n.set_x(rect[0].round());
            n.set_y(rect[1].round());
            n.set_width(rect[2].round().clamp(20.0, 20_000.0));
            n.set_height(rect[3].round().clamp(20.0, 20_000.0));
        }
        Ok(json!({ "ok": true }))
    }

    /// Deletes cards (with their arrows) and arrows.
    pub(crate) fn delete(&mut self, nodes: &[String], edges: &[String]) -> Result<Value, Fail> {
        let nodes: Vec<String> = nodes
            .iter()
            .filter(|n| self.canvas().node(n).is_some())
            .cloned()
            .collect();
        let edges: Vec<String> = edges
            .iter()
            .filter(|e| self.canvas().edge(e).is_some())
            .cloned()
            .collect();
        if nodes.is_empty() && edges.is_empty() {
            return Err(Fail::NothingToDelete);
        }
        self.checkpoint(None);
        self.canvas_mut()
            .edges_mut()
            .retain(|e| !edges.contains(e.id()));
        self.canvas_mut()
            .nodes_mut()
            .retain(|n| !nodes.contains(n.id()));
        self.canvas_mut().drop_loose_edges();
        Ok(json!({ "nodes": nodes, "edges": edges }))
    }
}
