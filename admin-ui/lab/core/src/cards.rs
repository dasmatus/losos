//! Cards: putting one down and changing its fields.

use crate::diagram::Diagram;
use crate::fail::Fail;
use crate::fields::TextField;
use crate::model::{Kind, Node};
use crate::style::{Background, Color, Limit, StyleKey};
use alloc::string::String;
use serde_json::{json, Map, Value};

/// A patch as the page sends it: keys to set, `null` to clear.
#[derive(losos_fields::Fields)]
#[fields(names(values), get, new)]
pub(crate) struct Patch<'a>(&'a Map<String, Value>);

impl Patch<'_> {
    /// A colour field: `null` or "" clears it.
    pub(crate) fn color(&self, slot: &mut Option<String>) -> Result<(), Fail> {
        match self.0.get("color") {
            None => Ok(()),
            Some(Value::Null) => {
                *slot = None;
                Ok(())
            }
            Some(Value::String(c)) if c.is_empty() => {
                *slot = None;
                Ok(())
            }
            Some(Value::String(c)) if Color::valid(c) => {
                *slot = Some(c.clone());
                Ok(())
            }
            Some(_) => Err(Fail::NotAColor),
        }
    }

    /// `styleAttributes`, merged key by key.
    pub(crate) fn style(&self, edge: bool, style: &mut Map<String, Value>) -> Result<(), Fail> {
        let Some(st) = self.0.get("styleAttributes") else {
            return Ok(());
        };
        let Value::Object(st) = st else {
            return Err(Fail::NotReadable);
        };
        for (k, v) in st {
            if v.is_null() {
                style.remove(k);
            } else if StyleKey::accepts(edge, k, v) {
                style.insert(k.clone(), v.clone());
            } else {
                return Err(Fail::NoSuchStyle);
            }
        }
        Ok(())
    }

    /// The `losos` keys, merged key by key.
    pub(crate) fn losos(&self, losos: &mut Map<String, Value>) -> Result<(), Fail> {
        match self.0.get("losos") {
            None => Ok(()),
            Some(Value::Object(m)) => {
                for (k, v) in m {
                    if v.is_null() {
                        losos.remove(k);
                    } else {
                        losos.insert(k.clone(), v.clone());
                    }
                }
                Ok(())
            }
            Some(_) => Err(Fail::NotReadable),
        }
    }

    pub(crate) fn number(&self, k: &str) -> Option<f64> {
        self.0.get(k)?.as_f64().filter(|f| f.is_finite())
    }

    /// Applies every card field in the patch to `n`.
    pub(crate) fn apply_to_card(&self, n: &mut Node) -> Result<(), Fail> {
        for f in TextField::all() {
            match self.0.get(f.key()) {
                None => {}
                Some(Value::Null) => *f.slot(n) = None,
                Some(Value::String(s)) if s.chars().count() <= f.max() => {
                    *f.slot(n) = Some(s.clone());
                }
                Some(_) => return Err(Fail::TooLong),
            }
        }
        match self.0.get("backgroundStyle") {
            None => {}
            Some(Value::Null) => n.set_background_style(None),
            Some(Value::String(s)) if Background::valid(s) => {
                n.set_background_style(Some(s.clone()));
            }
            Some(_) => return Err(Fail::NoSuchStyle),
        }
        self.color(n.color_mut())?;
        for (k, wide) in [("width", true), ("height", false)] {
            if self.0.contains_key(k) {
                let f = self
                    .number(k)
                    .ok_or(Fail::NeedsSize)?
                    .round()
                    .clamp(20.0, 20_000.0);
                if wide {
                    n.set_width(f);
                } else {
                    n.set_height(f);
                }
            }
        }
        self.style(false, n.style_mut())?;
        self.losos(n.losos_mut())
    }
}

impl Diagram {
    /// `{type, x, y, width?, height?, text?, ...}` → `{node}`.
    pub(crate) fn add_card(&mut self, spec: &Map<String, Value>) -> Result<Value, Fail> {
        let patch = Patch(spec);
        let kind = Kind::parse(spec.get("type").and_then(Value::as_str).unwrap_or("text"))
            .ok_or(Fail::NoSuchKind)?;
        if self.canvas().nodes().len() >= Limit::Nodes.get() {
            return Err(Fail::FullOfCards);
        }
        let (Some(left), Some(top)) = (patch.number("x"), patch.number("y")) else {
            return Err(Fail::NeedsPlace);
        };
        let id = self.next_id();
        let mut card = Node::blank(id, kind, (left.round(), top.round()), kind.first_size());
        patch.apply_to_card(&mut card)?;
        if kind == Kind::File && card.file().as_deref().is_none_or(str::is_empty) {
            return Err(Fail::FileNeedsFile);
        }
        if kind == Kind::Link && card.url().as_deref().is_none_or(str::is_empty) {
            return Err(Fail::LinkNeedsAddress);
        }
        self.checkpoint(None);
        let out = card.json();
        self.canvas_mut().nodes_mut().push(card.into());
        Ok(json!({ "node": out }))
    }

    /// `patch`: the card fields to change (`null` clears one).
    pub(crate) fn update_card(&mut self, id: &str, o: &Map<String, Value>) -> Result<Value, Fail> {
        let n = self.canvas().node(id).ok_or(Fail::NoSuchCard)?;
        let mut next = n.clone();
        Patch(o).apply_to_card(&mut next)?;
        if next == *n {
            return Ok(json!({ "node": n.json() }));
        }
        self.checkpoint(None);
        let v = next.json();
        if let Some(slot) = self.canvas_mut().node_mut(id) {
            *slot = next;
        }
        Ok(json!({ "node": v }))
    }
}
