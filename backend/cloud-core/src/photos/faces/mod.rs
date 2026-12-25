//! The maths around the two face models: reading the detector's output,
//! turning a face to where the other model expects it, and comparing the
//! 128 numbers it gives. The models themselves are run by the caller.

mod align;
mod detect;
mod embedding;
#[cfg(test)]
mod tests;

pub use align::Alignment;
pub use detect::{Detector, Found, Head, Maths, View};
pub use embedding::Embedding;
