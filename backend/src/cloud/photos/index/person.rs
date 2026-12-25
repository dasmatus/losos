//! One person's faces while they are grouped.

use super::super::faces;

#[derive(losos_fields::Fields)]
#[fields(get, edit(sum), new)]
pub(super) struct Person {
    id: i64,
    named: bool,
    /// The sum of its faces' embeddings; its direction is the average face.
    sum: Vec<f32>,
}

impl Person {
    pub(super) fn centre(&self) -> Vec<f32> {
        faces::normalised(self.sum.clone())
    }
}
