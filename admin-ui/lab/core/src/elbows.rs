//! Right-angled routes, and the points along a polyline or a curve that
//! labels sit on.

use crate::geom::Pt;
use crate::style::Side;
use alloc::{vec, vec::Vec};

/// A right-angled route from `a`, out on side `out_a`, to `b`, in on `out_b`.
#[derive(losos_fields::Fields)]
#[fields(build)]
pub(crate) struct Elbows {
    a: Pt,
    out_a: Side,
    b: Pt,
    out_b: Side,
}

impl Elbows {
    pub(crate) fn points(&self) -> Vec<Pt> {
        let stub = 24.0;
        let a1 = self.a.plus(self.out_a.normal(), stub);
        let b1 = self.b.plus(self.out_b.normal(), stub);
        let mut pts = vec![self.a, a1];
        match (self.out_a.across(), self.out_b.across()) {
            (true, true) => {
                let mx = f64::midpoint(a1.x(), b1.x());
                pts.extend([Pt::new(mx, a1.y()), Pt::new(mx, b1.y())]);
            }
            (false, false) => {
                let my = f64::midpoint(a1.y(), b1.y());
                pts.extend([Pt::new(a1.x(), my), Pt::new(b1.x(), my)]);
            }
            (true, false) => pts.push(Pt::new(b1.x(), a1.y())),
            (false, true) => pts.push(Pt::new(a1.x(), b1.y())),
        }
        pts.extend([b1, self.b]);
        pts.dedup();
        pts
    }

    /// The point halfway along a polyline.
    pub(crate) fn halfway(points: &[Pt]) -> Pt {
        let len: f64 = points.windows(2).map(|w| w[0].dist(w[1])).sum();
        let mut left = len / 2.0;
        for w in points.windows(2) {
            let seg = w[0].dist(w[1]);
            if seg >= left && seg > 0.0 {
                return w[0].along(w[1], left / seg);
            }
            left -= seg;
        }
        points[points.len() / 2]
    }

    /// A cubic Bézier's point at `t`.
    pub(crate) fn cubic(p: [Pt; 4], t: f64) -> Pt {
        let u = 1.0 - t;
        let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
        Pt::new(
            w.iter().zip(p).map(|(k, q)| k * q.x()).sum(),
            w.iter().zip(p).map(|(k, q)| k * q.y()).sum(),
        )
    }
}
