//! Where an arrow runs: from a side of one card to a side of another, as a
//! curve (Obsidian's way), a straight line (`pathfindingMethod: direct`) or
//! right angles (`square`, and `a-star`, which this editor draws the same).
//! A side the file does not name is the one facing the other card.

use crate::elbows::Elbows;
use crate::model::{Edge, Node};
use crate::style::Side;
use alloc::{format, string::String, vec::Vec};

#[derive(losos_fields::Fields)]
#[fields(get)]
pub(crate) struct Head {
    x: f64,
    y: f64,
    /// Degrees, the direction the arrow points in (0 is +x, 90 is +y).
    angle: f64,
    end: &'static str,
}

#[derive(losos_fields::Fields)]
#[fields(get(path, heads, from_side, to_side), copy(label))]
pub(crate) struct Route {
    /// SVG path data.
    path: String,
    label: (f64, f64),
    heads: Vec<Head>,
    from_side: &'static str,
    to_side: &'static str,
}

/// A point on the canvas.
#[derive(Clone, Copy, PartialEq, Debug, losos_fields::Fields)]
#[fields(names(x, y), get, new)]
pub(crate) struct Pt(f64, f64);

impl Pt {
    /// One decimal, as the path data writes it.
    pub(crate) fn tenth(v: f64) -> f64 {
        (v * 10.0).round() / 10.0
    }
    pub(crate) fn rounded(self) -> Pt {
        Pt(Pt::tenth(self.0), Pt::tenth(self.1))
    }
    pub(crate) fn svg(self) -> String {
        format!("{} {}", Pt::tenth(self.0), Pt::tenth(self.1))
    }
    pub(crate) fn plus(self, dir: Pt, by: f64) -> Pt {
        Pt(self.0 + dir.0 * by, self.1 + dir.1 * by)
    }
    pub(crate) fn mid(self, other: Pt) -> Pt {
        Pt(
            f64::midpoint(self.0, other.0),
            f64::midpoint(self.1, other.1),
        )
    }
    pub(crate) fn dist(self, other: Pt) -> f64 {
        (other.0 - self.0).hypot(other.1 - self.1)
    }
    /// The heading from `self` to `to`, in whole tenths of a degree.
    pub(crate) fn heading(self, to: Pt) -> f64 {
        Pt::tenth((to.1 - self.1).atan2(to.0 - self.0).to_degrees())
    }
    pub(crate) fn along(self, to: Pt, t: f64) -> Pt {
        Pt(self.0 + (to.0 - self.0) * t, self.1 + (to.1 - self.1) * t)
    }
}

impl Side {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Side::Top => "top",
            Side::Right => "right",
            Side::Bottom => "bottom",
            Side::Left => "left",
        }
    }
    /// The way out of a card on this side.
    pub(crate) fn normal(self) -> Pt {
        match self {
            Side::Top => Pt(0.0, -1.0),
            Side::Bottom => Pt(0.0, 1.0),
            Side::Left => Pt(-1.0, 0.0),
            Side::Right => Pt(1.0, 0.0),
        }
    }
    pub(crate) fn across(self) -> bool {
        matches!(self, Side::Left | Side::Right)
    }
}

impl Node {
    /// The side of `self` that faces `other`, weighed by the cards' sizes,
    /// so a wide card next to a tall one still picks the side a person would.
    pub(crate) fn facing(&self, other: &Node) -> Side {
        let (ax, ay) = self.center();
        let (bx, by) = other.center();
        let (dx, dy) = (bx - ax, by - ay);
        let sx = dx.abs() / f64::midpoint(self.width(), other.width()).max(1.0);
        let sy = dy.abs() / f64::midpoint(self.height(), other.height()).max(1.0);
        match (sx >= sy, dx >= 0.0, dy >= 0.0) {
            (true, true, _) => Side::Right,
            (true, false, _) => Side::Left,
            (false, _, true) => Side::Bottom,
            (false, _, false) => Side::Top,
        }
    }

    pub(crate) fn side_point(&self, side: Side) -> Pt {
        let (cx, cy) = self.center();
        match side {
            Side::Top => Pt(cx, self.y()),
            Side::Bottom => Pt(cx, self.bottom()),
            Side::Left => Pt(self.x(), cy),
            Side::Right => Pt(self.right(), cy),
        }
    }
}

impl Edge {
    /// The route of this arrow from `from` to `to`.
    pub(crate) fn route(&self, from: &Node, to: &Node) -> Route {
        let fs = self
            .from_side()
            .as_deref()
            .and_then(Side::parse)
            .unwrap_or_else(|| from.facing(to));
        let ts = self
            .to_side()
            .as_deref()
            .and_then(Side::parse)
            .unwrap_or_else(|| to.facing(from));
        let (a, b) = (from.side_point(fs), to.side_point(ts));
        let method = self
            .style()
            .get("pathfindingMethod")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        // `into_*`: where each end's arrow points from, the last stretch into it.
        let (path, label, into_a, into_b) = match method {
            "direct" => (format!("M{} L{}", a.svg(), b.svg()), a.mid(b), b, a),
            "square" | "a-star" => {
                let pts = Elbows::build()
                    .a(a)
                    .out_a(fs)
                    .b(b)
                    .out_b(ts)
                    .done()
                    .points();
                let d: String = pts
                    .iter()
                    .enumerate()
                    .map(|(i, p)| {
                        if i == 0 {
                            format!("M{}", p.svg())
                        } else {
                            format!(" L{}", p.svg())
                        }
                    })
                    .collect();
                (d, Elbows::halfway(&pts), pts[1], pts[pts.len() - 2])
            }
            _ => {
                let k = (a.dist(b) * 0.5).clamp(40.0, 260.0);
                let (c1, c2) = (a.plus(fs.normal(), k), b.plus(ts.normal(), k));
                let path = format!("M{} C{} {} {}", a.svg(), c1.svg(), c2.svg(), b.svg());
                (path, Elbows::cubic([a, c1, c2, b], 0.5), c1, c2)
            }
        };
        let mut heads = Vec::new();
        // JSON Canvas: fromEnd defaults to none, toEnd to arrow.
        if self.from_end().as_deref() == Some("arrow") {
            let p = a.rounded();
            heads.push(Head {
                x: p.0,
                y: p.1,
                angle: into_a.heading(a),
                end: "from",
            });
        }
        if self.to_end().as_deref() != Some("none") {
            let p = b.rounded();
            heads.push(Head {
                x: p.0,
                y: p.1,
                angle: into_b.heading(b),
                end: "to",
            });
        }
        Route {
            path,
            label: (Pt::tenth(label.0), Pt::tenth(label.1)),
            heads,
            from_side: fs.label(),
            to_side: ts.label(),
        }
    }
}
