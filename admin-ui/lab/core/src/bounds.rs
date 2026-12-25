//! The box a set of cards spans.

use crate::model::Node;

/// The box `nodes` span: left, top, right, bottom.
#[derive(losos_fields::Fields)]
#[fields(get)]
pub(crate) struct Bounds {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

impl Bounds {
    pub(crate) fn of(nodes: &[&Node]) -> Option<Bounds> {
        if nodes.is_empty() {
            return None;
        }
        let fold = |f: fn(&Node) -> f64, start: f64, pick: fn(f64, f64) -> f64| {
            nodes.iter().map(|n| f(n)).fold(start, pick)
        };
        Some(Bounds {
            left: fold(super::model::Node::x, f64::INFINITY, f64::min),
            top: fold(super::model::Node::y, f64::INFINITY, f64::min),
            right: fold(Node::right, f64::NEG_INFINITY, f64::max),
            bottom: fold(Node::bottom, f64::NEG_INFINITY, f64::max),
        })
    }
}
