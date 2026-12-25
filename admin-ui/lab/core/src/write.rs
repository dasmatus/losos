//! Cards and arrows written out as JSON Canvas has them.

use crate::model::{Edge, Node};
use alloc::{format, string::String};
use serde_json::{Map, Value};

impl Node {
    /// The card as JSON Canvas writes it, unknown keys included.
    pub(crate) fn json(&self) -> Value {
        let mut m = Map::new();
        m.insert("id".into(), self.id().clone().into());
        m.insert("type".into(), self.kind().name().into());
        for (k, v) in [
            ("x", self.x()),
            ("y", self.y()),
            ("width", self.width()),
            ("height", self.height()),
        ] {
            m.insert(k.into(), Out::int(v));
        }
        let texts = [
            ("color", self.color()),
            ("text", self.text()),
            ("file", self.file()),
            ("subpath", self.subpath()),
            ("url", self.url()),
            ("label", self.label()),
            ("background", self.background()),
            ("backgroundStyle", self.background_style()),
        ];
        Out::texts(&mut m, &texts);
        Out::objects(&mut m, self.style(), self.losos(), self.extra());
        Value::Object(m)
    }
}

impl Edge {
    pub(crate) fn json(&self) -> Value {
        let mut m = Map::new();
        m.insert("id".into(), self.id().clone().into());
        m.insert("fromNode".into(), self.from_node().clone().into());
        Out::texts(
            &mut m,
            &[("fromSide", self.from_side()), ("fromEnd", self.from_end())],
        );
        m.insert("toNode".into(), self.to_node().clone().into());
        let rest = [
            ("toSide", self.to_side()),
            ("toEnd", self.to_end()),
            ("color", self.color()),
            ("label", self.label()),
        ];
        Out::texts(&mut m, &rest);
        Out::objects(&mut m, self.style(), self.losos(), self.extra());
        Value::Object(m)
    }
}

/// Writing JSON Canvas values.
struct Out;

impl Out {
    /// Positions and sizes are integers in JSON Canvas.
    fn int(x: f64) -> Value {
        // Clamped on the way in, so "{:.0}" is a plain integer.
        serde_json::from_str(&format!("{:.0}", x.round() + 0.0)).unwrap_or(Value::from(0))
    }
    fn texts(m: &mut Map<String, Value>, list: &[(&str, &Option<String>)]) {
        for (k, v) in list {
            if let Some(v) = v {
                m.insert((*k).into(), v.clone().into());
            }
        }
    }
    fn objects(
        m: &mut Map<String, Value>,
        style: &Map<String, Value>,
        losos: &Map<String, Value>,
        extra: &Map<String, Value>,
    ) {
        if !style.is_empty() {
            m.insert("styleAttributes".into(), Value::Object(style.clone()));
        }
        if !losos.is_empty() {
            m.insert("losos".into(), Value::Object(losos.clone()));
        }
        for (k, v) in extra {
            m.entry(k.clone()).or_insert_with(|| v.clone());
        }
    }
}
