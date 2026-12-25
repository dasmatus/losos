//! What a card is made of, and where its edges lie.

use super::{Kind, Node};
use alloc::string::String;
use serde_json::Map;

impl Node {
    pub(crate) fn blank(id: String, kind: Kind, at: (f64, f64), size: (f64, f64)) -> Node {
        Node {
            id,
            kind,
            x: at.0,
            y: at.1,
            width: size.0,
            height: size.1,
            color: None,
            text: (kind == Kind::Text).then(String::new),
            file: None,
            subpath: None,
            url: None,
            label: None,
            background: None,
            background_style: None,
            style: Map::new(),
            losos: Map::new(),
            extra: Map::new(),
        }
    }
    pub(crate) fn right(&self) -> f64 {
        self.x + self.width
    }
    pub(crate) fn bottom(&self) -> f64 {
        self.y + self.height
    }
    pub(crate) fn center(&self) -> (f64, f64) {
        (self.x + self.width / 2.0, self.y + self.height / 2.0)
    }
    /// Lies wholly inside `g`, the way Obsidian decides what a group carries.
    pub(crate) fn inside(&self, group: &Node) -> bool {
        self.id != group.id
            && self.x >= group.x
            && self.y >= group.y
            && self.right() <= group.right()
            && self.bottom() <= group.bottom()
    }
}
