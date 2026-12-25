//! Arrows: drawing one between two cards and changing it.

use crate::cards::Patch;
use crate::diagram::{Diagram, Text};
use crate::fail::Fail;
use crate::model::Edge;
use crate::style::{End, Limit, Side};
use alloc::string::String;
use serde_json::{json, Map, Value};

/// One end of an arrow: where it leaves or reaches a card.
#[derive(Clone, Copy)]
enum Tip {
    From,
    To,
}

impl Tip {
    fn side(self, e: &mut Edge) -> &mut Option<String> {
        match self {
            Tip::From => e.from_side_mut(),
            Tip::To => e.to_side_mut(),
        }
    }
    fn end(self, e: &mut Edge) -> &mut Option<String> {
        match self {
            Tip::From => e.from_end_mut(),
            Tip::To => e.to_end_mut(),
        }
    }
    fn node(self, e: &mut Edge) -> &mut String {
        match self {
            Tip::From => e.from_node_mut(),
            Tip::To => e.to_node_mut(),
        }
    }
    fn keys(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Tip::From => ("fromSide", "fromEnd", "fromNode"),
            Tip::To => ("toSide", "toEnd", "toNode"),
        }
    }
}

impl Patch<'_> {
    /// One optional text field checked by `ok`, `null` clearing it.
    fn choice(
        &self,
        key: &str,
        slot: &mut Option<String>,
        ok: fn(&str) -> bool,
        fail: Fail,
    ) -> Result<(), Fail> {
        match self.values().get(key) {
            None => Ok(()),
            Some(Value::Null) => {
                *slot = None;
                Ok(())
            }
            Some(Value::String(s)) if ok(s) => {
                *slot = Some(s.clone());
                Ok(())
            }
            Some(_) => Err(fail),
        }
    }

    /// Applies the arrow fields in the patch to `e` (not its cards).
    pub(crate) fn apply_to_arrow(&self, e: &mut Edge) -> Result<(), Fail> {
        for tip in [Tip::From, Tip::To] {
            let (side, end, _) = tip.keys();
            self.choice(
                side,
                tip.side(e),
                |s| Side::parse(s).is_some(),
                Fail::NoSuchSide,
            )?;
            self.choice(end, tip.end(e), End::valid, Fail::NoSuchEnd)?;
        }
        match self.values().get("label") {
            None => {}
            Some(Value::Null) => e.set_label(None),
            Some(Value::String(s)) if s.is_empty() => e.set_label(None),
            Some(Value::String(s)) if s.chars().count() <= Limit::LabelChars.get() => {
                e.set_label(Some(s.clone()));
            }
            Some(_) => return Err(Fail::TooLong),
        }
        self.color(e.color_mut())?;
        self.style(true, e.style_mut())?;
        self.losos(e.losos_mut())
    }
}

impl Diagram {
    /// `{fromNode, fromSide?, toNode, toSide?, fromEnd?, toEnd?, label?,
    /// color?, styleAttributes?}` → `{edge}`.
    pub(crate) fn connect(&mut self, o: &Map<String, Value>) -> Result<Value, Fail> {
        let text = |k: &str| o.get(k).and_then(Value::as_str).unwrap_or("");
        let (from, to) = (text("fromNode"), text("toNode"));
        if self.canvas().node(from).is_none() || self.canvas().node(to).is_none() {
            return Err(Fail::NoSuchCard);
        }
        if from == to {
            return Err(Fail::SameCard);
        }
        if self.canvas().edges().len() >= Limit::Edges.get() {
            return Err(Fail::FullOfArrows);
        }
        let mut e = Edge::between(self.next_id(), from, to);
        Patch::new(o).apply_to_arrow(&mut e)?;
        self.checkpoint(None);
        let v = e.json();
        self.canvas_mut().edges_mut().push(e.into());
        Ok(json!({ "edge": v }))
    }

    /// The arrow fields to change, plus `fromNode` / `toNode` to move an end.
    pub(crate) fn update_arrow(&mut self, id: &str, o: &Map<String, Value>) -> Result<Value, Fail> {
        let e = self.canvas().edge(id).ok_or(Fail::NoSuchArrow)?;
        let mut next = e.clone();
        Patch::new(o).apply_to_arrow(&mut next)?;
        for tip in [Tip::From, Tip::To] {
            if let Some(card) = o.get(tip.keys().2).and_then(Value::as_str) {
                if self.canvas().node(card).is_none() {
                    return Err(Fail::NoSuchCard);
                }
                *tip.node(&mut next) = card.into();
            }
        }
        if *next.from_node() == *next.to_node() {
            return Err(Fail::SameCard);
        }
        if next == *e {
            return Ok(json!({ "edge": e.json() }));
        }
        self.checkpoint(None);
        let v = next.json();
        if let Some(slot) = self.canvas_mut().edge_mut(id) {
            *slot = next;
        }
        Ok(json!({ "edge": v }))
    }

    /// Names the diagram; the name travels in the file as `losos.name`.
    pub(crate) fn rename(&mut self, name: &str) -> Result<Value, Fail> {
        let name = name.trim();
        if name.is_empty() {
            return Err(Fail::NeedsName);
        }
        if name.chars().count() > Limit::NameChars.get() || name.chars().any(char::is_control) {
            return Err(Fail::NameTooLong);
        }
        self.set_name(Text::cut(name, Limit::NameChars.get()));
        self.set_dirty(true);
        Ok(json!({ "name": self.name() }))
    }
}
