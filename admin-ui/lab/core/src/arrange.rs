//! Moving, sizing, deleting, stacking and grouping cards.

mod size;

use crate::bounds::Bounds;
use crate::diagram::{Diagram, Text};
use crate::fail::Fail;
use crate::model::{Kind, Node};
use crate::style::Limit;
use alloc::rc::Rc;
use alloc::{string::String, vec::Vec};
use serde_json::{json, Value};

/// Where a stack of cards goes.
pub(crate) enum Stack {
    Front,
    Back,
}

impl Stack {
    pub(crate) fn parse(how: &str) -> Option<Stack> {
        match how {
            "front" => Some(Stack::Front),
            "back" => Some(Stack::Back),
            _ => None,
        }
    }
}

impl Diagram {
    /// `ids` and, with each group among them, what lies inside it.
    fn with_contents(&self, ids: &[String]) -> Vec<String> {
        let mut moving: Vec<String> = Vec::new();
        for id in ids {
            if self.canvas().node(id).is_some() && !moving.contains(id) {
                moving.push(id.clone());
            }
        }
        let mut i = 0;
        while i < moving.len() {
            if let Some(g) = self
                .canvas()
                .node(&moving[i])
                .filter(|n| n.kind() == Kind::Group)
            {
                let inner: Vec<String> = self
                    .canvas()
                    .nodes()
                    .iter()
                    .filter(|c| c.inside(g) && !moving.contains(c.id()))
                    .map(|c| c.id().clone())
                    .collect();
                moving.extend(inner);
            }
            i += 1;
        }
        moving
    }

    /// Moves cards by (`dx`, `dy`); a drag's steps share `gesture`.
    pub(crate) fn move_cards(
        &mut self,
        ids: &[String],
        by: (f64, f64),
        gesture: u64,
    ) -> Result<Value, Fail> {
        if !by.0.is_finite() || !by.1.is_finite() {
            return Err(Fail::NeedsPlace);
        }
        let moving = self.with_contents(ids);
        if moving.is_empty() {
            return Err(Fail::NoSuchCard);
        }
        self.checkpoint(Some(gesture));
        for n in self
            .canvas_mut()
            .nodes_mut()
            .iter_mut()
            .filter(|n| moving.contains(n.id()))
            .map(Rc::make_mut)
        {
            *n.x_mut() += by.0;
            *n.y_mut() += by.1;
        }
        Ok(json!({ "moved": moving }))
    }

    /// To the front or the back. Groups are drawn under the other cards
    /// whatever their order, as in Obsidian.
    pub(crate) fn stack(&mut self, ids: &[String], how: &Stack) -> Result<Value, Fail> {
        let (mut picked, mut rest): (Vec<Rc<Node>>, Vec<Rc<Node>>) = self
            .canvas()
            .nodes()
            .iter()
            .cloned()
            .partition(|n| ids.contains(n.id()));
        if picked.is_empty() {
            return Err(Fail::NoSuchCard);
        }
        self.checkpoint(None);
        self.canvas_mut().set_nodes(match how {
            Stack::Front => {
                rest.append(&mut picked);
                rest
            }
            Stack::Back => {
                picked.append(&mut rest);
                picked
            }
        });
        Ok(json!({ "ok": true }))
    }

    /// A group around the cards, 40 units clear on every side, labelled.
    pub(crate) fn group(&mut self, ids: &[String], label: &str) -> Result<Value, Fail> {
        let picked = self.canvas().picked(ids);
        let b = Bounds::of(&picked).ok_or(Fail::PickCards)?;
        let pad = 40.0;
        let at = (b.left() - pad, b.top() - pad);
        let size = (
            b.right() - b.left() + 2.0 * pad,
            b.bottom() - b.top() + 2.0 * pad,
        );
        self.checkpoint(None);
        let mut g = Node::blank(self.next_id(), Kind::Group, at, size);
        if !label.trim().is_empty() {
            g.set_label(Some(Text::cut(label.trim(), Limit::LabelChars.get())));
        }
        let v = g.json();
        // Under everything, so it never hides the cards it holds.
        self.canvas_mut().nodes_mut().insert(0, Rc::new(g));
        Ok(json!({ "node": v }))
    }

    /// Takes the group away and keeps what it held.
    pub(crate) fn ungroup(&mut self, ids: &[String]) -> Result<Value, Fail> {
        let groups: Vec<String> = self
            .canvas()
            .picked(ids)
            .iter()
            .filter(|n| n.kind() == Kind::Group)
            .map(|n| n.id().clone())
            .collect();
        if groups.is_empty() {
            return Err(Fail::PickCards);
        }
        let inner: Vec<String> = self
            .canvas()
            .nodes()
            .iter()
            .filter(|c| {
                groups
                    .iter()
                    .any(|g| self.canvas().node(g).is_some_and(|g| c.inside(g)))
            })
            .map(|c| c.id().clone())
            .collect();
        self.checkpoint(None);
        self.canvas_mut()
            .nodes_mut()
            .retain(|n| !groups.contains(n.id()));
        self.canvas_mut().drop_loose_edges();
        Ok(json!({ "nodes": inner }))
    }
}
