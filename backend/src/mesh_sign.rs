//! Signatures on the mesh's configuration mirror: `losos-mesh-core`'s, which
//! makes and checks them without touching a file or the clock.

pub use losos_mesh_core::{Fault, Held, MeshKey, Seal, Signed};
