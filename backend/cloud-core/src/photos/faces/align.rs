//! Turning a face to where `SFace` expects its eyes, nose and mouth.

use losos_convert::Single;

/// The similarity transform that fits a face's five points best on the
/// template (Umeyama), read backwards: from the 112 by 112 input to the
/// picture.
#[derive(Debug, Clone, Copy)]
pub struct Alignment {
    /// The first column of the turn and scale, `[m00 -m01; m01 m00]`.
    turn: (f32, f32),
    determinant: f32,
    /// The middle of the face's points, and of the template's.
    face: (f32, f32),
    template: (f32, f32),
}

impl Alignment {
    /// The side of the picture the model takes.
    #[must_use]
    pub const fn side() -> usize {
        112
    }

    /// Where `SFace` expects the five points on its input.
    #[must_use]
    pub const fn template() -> [[f32; 2]; 5] {
        [
            [38.2946, 51.6963],
            [73.5318, 51.5014],
            [56.0252, 71.7366],
            [41.5493, 92.3655],
            [70.7299, 92.2041],
        ]
    }

    fn middle(points: &[[f32; 2]; 5]) -> (f32, f32) {
        let (x, y) = points
            .iter()
            .fold((0.0, 0.0), |(x, y), point| (x + point[0], y + point[1]));
        (x / 5.0, y / 5.0)
    }

    /// The transform for a face with these points.
    #[must_use]
    pub fn of(points: &[[f32; 2]; 5]) -> Self {
        let expected = Self::template();
        let (face, template) = (Self::middle(points), Self::middle(&expected));
        let (mut along, mut across, mut spread) = (0f32, 0f32, 0f32);
        for (from, to) in points.iter().zip(expected.iter()) {
            let (px, py) = (from[0] - face.0, from[1] - face.1);
            let (qx, qy) = (to[0] - template.0, to[1] - template.1);
            along += px * qx + py * qy;
            across += px * qy - py * qx;
            spread += px * px + py * py;
        }
        let spread = spread.max(f32::EPSILON);
        let turn = (along / spread, across / spread);
        Alignment {
            turn,
            determinant: (turn.0 * turn.0 + turn.1 * turn.1).max(f32::EPSILON),
            face,
            template,
        }
    }

    /// Where in the picture the input's pixel comes from.
    #[must_use]
    pub fn source(&self, x: usize, y: usize) -> (f32, f32) {
        let (qx, qy) = (x.single() - self.template.0, y.single() - self.template.1);
        let (m00, m01) = self.turn;
        (
            (m00 * qx + m01 * qy) / self.determinant + self.face.0,
            (-m01 * qx + m00 * qy) / self.determinant + self.face.1,
        )
    }

    /// Four neighbouring pixels blended (bilinear): left and right of the
    /// upper row, then of the lower, at `x` and `y` between them.
    #[must_use]
    pub fn blend(pixels: [f32; 4], x: f32, y: f32) -> f32 {
        pixels[0] * (1.0 - x) * (1.0 - y)
            + pixels[1] * x * (1.0 - y)
            + pixels[2] * (1.0 - x) * y
            + pixels[3] * x * y
    }
}
