//! Lining cards up along an edge or a centre line, and spreading them out
//! with even gaps, as the align bar of a design tool does.

use crate::bounds::Bounds;
use crate::diagram::Diagram;
use crate::fail::Fail;
use crate::model::Node;
use alloc::{string::String, vec::Vec};
use serde_json::{json, Value};

pub(crate) enum Align {
    Left,
    Center,
    Right,
    Top,
    Middle,
    Bottom,
    /// Even gaps from left to right.
    Across,
    /// Even gaps from top to bottom.
    Down,
}

impl Align {
    pub(crate) fn parse(how: &str) -> Option<Align> {
        match how {
            "left" => Some(Align::Left),
            "center" => Some(Align::Center),
            "right" => Some(Align::Right),
            "top" => Some(Align::Top),
            "middle" => Some(Align::Middle),
            "bottom" => Some(Align::Bottom),
            "horizontal" => Some(Align::Across),
            "vertical" => Some(Align::Down),
            _ => None,
        }
    }

    /// Where each card goes; `nodes` holds two or more.
    fn place(&self, nodes: &mut [Node], b: &Bounds) {
        match self {
            Align::Left => nodes.iter_mut().for_each(|n| n.set_x(b.left())),
            Align::Right => nodes
                .iter_mut()
                .for_each(|n| n.set_x(b.right() - n.width())),
            Align::Center => nodes
                .iter_mut()
                .for_each(|n| n.set_x(((b.left() + b.right() - n.width()) / 2.0).round())),
            Align::Top => nodes.iter_mut().for_each(|n| n.set_y(b.top())),
            Align::Bottom => nodes
                .iter_mut()
                .for_each(|n| n.set_y(b.bottom() - n.height())),
            Align::Middle => nodes
                .iter_mut()
                .for_each(|n| n.set_y(((b.top() + b.bottom() - n.height()) / 2.0).round())),
            Align::Across => Align::spread(nodes, b.right() - b.left(), b.left(), true),
            Align::Down => Align::spread(nodes, b.bottom() - b.top(), b.top(), false),
        }
    }

    fn spread(nodes: &mut [Node], span: f64, start: f64, across: bool) {
        nodes.sort_by(|a, b| {
            if across {
                a.x().total_cmp(&b.x())
            } else {
                a.y().total_cmp(&b.y())
            }
        });
        let size = |n: &Node| if across { n.width() } else { n.height() };
        let total: f64 = nodes.iter().map(size).sum();
        let gaps = f64::from(u32::try_from(nodes.len() - 1).unwrap_or(u32::MAX));
        let gap = ((span - total) / gaps).max(0.0);
        let mut at = start;
        for n in nodes.iter_mut() {
            if across {
                n.set_x(at.round());
            } else {
                n.set_y(at.round());
            }
            at += size(n) + gap;
        }
    }
}

impl Diagram {
    pub(crate) fn align(&mut self, ids: &[String], how: &str) -> Result<Value, Fail> {
        let how = Align::parse(how).ok_or(Fail::NoSuchAlignment)?;
        let mut nodes: Vec<Node> = self.canvas().picked(ids).into_iter().cloned().collect();
        if nodes.len() < 2 {
            return Err(Fail::PickTwo);
        }
        let refs: Vec<&Node> = nodes.iter().collect();
        let b = Bounds::of(&refs).ok_or(Fail::PickTwo)?;
        how.place(&mut nodes, &b);
        self.checkpoint(None);
        for n in nodes {
            if let Some(slot) = self.canvas_mut().node_mut(n.id()) {
                slot.set_x(n.x());
                slot.set_y(n.y());
            }
        }
        Ok(json!({ "ok": true }))
    }
}
