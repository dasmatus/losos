//! About how much memory a canvas holds, for the undo history's limit.

use crate::model::{Canvas, Edge, Node};
use alloc::collections::BTreeSet;
use alloc::rc::Rc;
use alloc::string::String;
use serde_json::{Map, Value};

impl Canvas {
    /// The bytes this canvas holds that `other` does not share with it.
    pub(crate) fn bytes_beside(&self, other: &Canvas) -> usize {
        let cards: BTreeSet<*const Node> = other.nodes().iter().map(Rc::as_ptr).collect();
        let arrows: BTreeSet<*const Edge> = other.edges().iter().map(Rc::as_ptr).collect();
        let own_cards = self
            .nodes()
            .iter()
            .filter(|card| !cards.contains(&Rc::as_ptr(card)))
            .map(|card| card.bytes());
        let own_arrows = self
            .edges()
            .iter()
            .filter(|arrow| !arrows.contains(&Rc::as_ptr(arrow)))
            .map(|arrow| arrow.bytes());
        let lists = size_of_val(self.nodes().as_slice()) + size_of_val(self.edges().as_slice());
        lists + own_cards.sum::<usize>() + own_arrows.sum::<usize>()
    }
}

impl Node {
    fn bytes(&self) -> usize {
        let texts = [
            self.color(),
            self.text(),
            self.file(),
            self.subpath(),
            self.url(),
            self.label(),
            self.background(),
            self.background_style(),
        ];
        size_of::<Node>()
            + self.id().len()
            + Weight::texts(&texts)
            + Weight::objects(&[self.style(), self.losos(), self.extra()])
    }
}

impl Edge {
    fn bytes(&self) -> usize {
        let texts = [
            self.from_side(),
            self.from_end(),
            self.to_side(),
            self.to_end(),
            self.color(),
            self.label(),
        ];
        size_of::<Edge>()
            + self.id().len()
            + self.from_node().len()
            + self.to_node().len()
            + Weight::texts(&texts)
            + Weight::objects(&[self.style(), self.losos(), self.extra()])
    }
}

/// Adding up text and JSON.
struct Weight;

impl Weight {
    fn texts(list: &[&Option<String>]) -> usize {
        list.iter()
            .filter_map(|text| text.as_ref().map(String::len))
            .sum()
    }

    fn objects(list: &[&Map<String, Value>]) -> usize {
        list.iter().map(|object| Weight::object(object)).sum()
    }

    fn object(object: &Map<String, Value>) -> usize {
        object
            .iter()
            .map(|(key, value)| size_of::<String>() + key.len() + Weight::value(value))
            .sum()
    }

    fn value(value: &Value) -> usize {
        let held = match value {
            Value::String(text) => text.len(),
            Value::Array(items) => items.iter().map(Weight::value).sum(),
            Value::Object(object) => Weight::object(object),
            Value::Null | Value::Bool(_) | Value::Number(_) => 0,
        };
        size_of::<Value>() + held
    }
}
