//! The box a set of cards spans.

use crate::model::Node;

/// The box `nodes` span: left, top, right, bottom.
pub(crate) struct Bounds {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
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
            left: fold(|n| n.x, f64::INFINITY, f64::min),
            top: fold(|n| n.y, f64::INFINITY, f64::min),
            right: fold(Node::right, f64::NEG_INFINITY, f64::max),
            bottom: fold(Node::bottom, f64::NEG_INFINITY, f64::max),
        })
    }
}
