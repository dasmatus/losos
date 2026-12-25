//! `YuNet`'s output read as faces, and the overlapping finds sorted out.

use alloc::vec;
use alloc::vec::Vec;
use losos_convert::Single;

/// A face, in the picture's own pixels.
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(get(score), copy(rect, points), build)]
pub struct Found {
    score: f32,
    /// Left, top, width, height.
    rect: [f32; 4],
    points: [[f32; 2]; 5],
}

/// What the maths needs of the platform's floats.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(new)]
pub struct Maths {
    sqrt: fn(f32) -> f32,
    exp: fn(f32) -> f32,
}

/// The square the detector looked at: `scale` times the picture, starting
/// at `at` in that scaled copy.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(new)]
pub struct View {
    scale: f32,
    at: (u32, u32),
}

impl View {
    /// A point of the square in the picture's own pixels.
    fn back(&self, x: f32, y: f32) -> [f32; 2] {
        let (left, top) = (self.at.0.single(), self.at.1.single());
        [(x + left) / self.scale, (y + top) / self.scale]
    }
}

/// One of the detector's three grids, by the pixels between its cells.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(build)]
pub struct Head<'a> {
    stride: usize,
    scores: &'a [f32],
    objects: &'a [f32],
    boxes: &'a [f32],
    points: &'a [f32],
}

impl Head<'_> {
    /// The grids' strides, in the order they are read.
    #[must_use]
    pub fn strides() -> [usize; 3] {
        [8, 16, 32]
    }

    /// Every face of the grid, in the picture's own pixels.
    #[must_use]
    pub fn faces(&self, view: &View, maths: Maths) -> Vec<Found> {
        (0..self.scores.len().min(self.objects.len()))
            .filter_map(|cell| self.face(cell, view, maths))
            .collect()
    }

    /// The face at `cell`, unless the detector is less than 0.8 sure or the
    /// face is under 20 of its pixels, too few to tell anyone apart by.
    fn face(&self, cell: usize, view: &View, maths: Maths) -> Option<Found> {
        let sure = self.scores[cell].clamp(0.0, 1.0) * self.objects[cell].clamp(0.0, 1.0);
        let score = (maths.sqrt)(sure);
        if score < 0.8 || self.boxes.len() < 4 * cell + 4 || self.points.len() < 10 * cell + 10 {
            return None;
        }
        let columns = Detector::side() / self.stride;
        let step = self.stride.single();
        let (row, column) = ((cell / columns).single(), (cell % columns).single());
        let center_x = (column + self.boxes[4 * cell]) * step;
        let center_y = (row + self.boxes[4 * cell + 1]) * step;
        let width = (maths.exp)(self.boxes[4 * cell + 2]) * step;
        let height = (maths.exp)(self.boxes[4 * cell + 3]) * step;
        if !(width.is_finite() && height.is_finite()) || width.min(height) < 20.0 {
            return None;
        }
        let mut points = [[0f32; 2]; 5];
        for (n, point) in points.iter_mut().enumerate() {
            *point = view.back(
                (self.points[10 * cell + 2 * n] + column) * step,
                (self.points[10 * cell + 2 * n + 1] + row) * step,
            );
        }
        let [x, y] = view.back(center_x - width / 2.0, center_y - height / 2.0);
        Some(Found {
            score,
            rect: [x, y, width / view.scale, height / view.scale],
            points,
        })
    }
}

/// How the detector is shown a picture, and what its finds come to.
#[derive(Debug, Clone, Copy)]
pub struct Detector;

impl Detector {
    /// The side the detector looks at; a picture is scaled to fit it.
    #[must_use]
    pub const fn side() -> usize {
        640
    }

    /// Where the squares start along a side: both ends and the middle, so
    /// every face of the detector's size is whole in one of them.
    #[must_use]
    pub fn tiles(length: u32) -> Vec<u32> {
        let side = u32::try_from(Self::side()).unwrap_or(u32::MAX);
        if length <= side {
            return vec![0];
        }
        let mut at = vec![0, (length - side) / 2, length - side];
        at.dedup();
        at
    }

    /// The best of overlapping finds, the others dropped.
    #[must_use]
    pub fn suppress(mut found: Vec<Found>) -> Vec<Found> {
        found.sort_by(|a, b| b.score.total_cmp(&a.score));
        let mut kept: Vec<Found> = Vec::new();
        for face in found {
            if kept.iter().all(|other| other.overlap(&face) < 0.3) {
                kept.push(face);
            }
        }
        kept
    }
}

impl Found {
    /// Intersection over union.
    fn overlap(&self, other: &Found) -> f32 {
        let (one, two) = (&self.rect, &other.rect);
        let (left, top) = (one[0].max(two[0]), one[1].max(two[1]));
        let (right, bottom) = (
            (one[0] + one[2]).min(two[0] + two[2]),
            (one[1] + one[3]).min(two[1] + two[3]),
        );
        let shared = (right - left).max(0.0) * (bottom - top).max(0.0);
        let union = one[2] * one[3] + two[2] * two[3] - shared;
        if union <= 0.0 {
            0.0
        } else {
            shared / union
        }
    }
}
