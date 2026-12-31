//! What a file holds that this editor cannot draw: a card of a kind it does
//! not know or with no size, an arrow at such a card, whatever is over the
//! limits. It is never shown, and goes back into the file as it came.

use super::{Canvas, Edge, Node};
use crate::file::Parsed;
use alloc::collections::BTreeSet;
use alloc::vec::Vec;
use serde_json::Value;

#[derive(Clone, Debug, Default, PartialEq, losos_fields::Fields)]
#[fields(get)]
pub(crate) struct Unread {
    nodes: Vec<Value>,
    edges: Vec<Value>,
}

impl Unread {
    /// The parts of `doc` that did not make it onto `canvas`. A second card
    /// or arrow with the same id, and an arrow with no card at an end, are
    /// left out for good.
    pub(crate) fn of(doc: &Parsed, canvas: &Canvas) -> Unread {
        let drawn: BTreeSet<&str> = canvas.nodes().iter().map(|n| n.id().as_str()).collect();
        let joined: BTreeSet<&str> = canvas.edges().iter().map(|e| e.id().as_str()).collect();
        let nodes: Vec<Value> = doc
            .nodes()
            .iter()
            .filter(|v| Node::read(v).is_none_or(|n| !drawn.contains(n.id().as_str())))
            .cloned()
            .collect();
        let hidden: BTreeSet<&str> = nodes.iter().filter_map(|v| v["id"].as_str()).collect();
        let known = |id: &str| drawn.contains(id) || hidden.contains(id);
        let edges = doc
            .edges()
            .iter()
            .filter(|v| {
                Edge::read(v).is_none_or(|e| {
                    !joined.contains(e.id().as_str()) && known(e.from_node()) && known(e.to_node())
                })
            })
            .cloned()
            .collect();
        Unread { nodes, edges }
    }
}
