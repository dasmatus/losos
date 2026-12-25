//! A diagram the tests drive through the same calls the page makes.

use losos_lab_core::DiagramCore;
use serde_json::{json, Value};

#[derive(losos_fields::Fields)]
#[fields(get, edit)]
pub(crate) struct Page {
    core: DiagramCore,
}

impl Page {
    pub(crate) fn new() -> Page {
        Page {
            core: DiagramCore::new(1.0),
        }
    }

    pub(crate) fn read(text: &str) -> Value {
        serde_json::from_str(text).unwrap_or(Value::Null)
    }

    pub(crate) fn snap(&self) -> Value {
        Page::read(&self.core.snapshot())
    }

    pub(crate) fn nodes(&self) -> Vec<Value> {
        self.snap()["nodes"].as_array().cloned().unwrap_or_default()
    }

    pub(crate) fn edges(&self) -> Vec<Value> {
        self.snap()["edges"].as_array().cloned().unwrap_or_default()
    }

    /// The file the page would download.
    pub(crate) fn file(&self) -> Value {
        Page::read(
            Page::read(&self.core.export())["text"]
                .as_str()
                .unwrap_or(""),
        )
    }

    pub(crate) fn open(&mut self, doc: &Value, name: &str) -> Value {
        Page::read(&self.core.open(&doc.to_string(), name))
    }

    pub(crate) fn card(&mut self, spec: &Value) -> String {
        let r = Page::read(&self.core.add_card(&spec.to_string()));
        assert!(r.get("error").is_none(), "{r}");
        r["node"]["id"].as_str().unwrap_or_default().to_string()
    }

    pub(crate) fn text_card(&mut self, x: i64, y: i64, text: &str) -> String {
        self.card(&json!({ "type": "text", "x": x, "y": y, "text": text }))
    }

    pub(crate) fn arrow(&mut self, from: &str, to: &str) -> String {
        let r = Page::read(
            &self
                .core
                .connect(&json!({ "fromNode": from, "toNode": to }).to_string()),
        );
        assert!(r.get("error").is_none(), "{r}");
        r["edge"]["id"].as_str().unwrap_or_default().to_string()
    }

    pub(crate) fn node(&self, id: &str) -> Value {
        self.nodes()
            .into_iter()
            .find(|n| n["id"] == json!(id))
            .unwrap_or(Value::Null)
    }
}
