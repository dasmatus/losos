//! The mesh's shared configuration, and how the boxes keep in step: over
//! hivemind, through signed copies that hold no secret and no token.

mod mesh;
mod name;
mod own;
mod path;
mod sync;

pub use mesh::Mesh;
pub use name::BoxName;
pub use own::Own;
pub use path::MeshPath;
pub use sync::{Mark, MeshPlan, SignedCopy};

#[cfg(test)]
mod tests;
