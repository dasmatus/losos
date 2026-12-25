//! An install from the mesh's mirror (`losos-ctl provision`): what is read
//! from it, why it is refused, and how the finished box is recorded.

mod mirror;
mod note;
mod refusal;

pub use mirror::Mirror;
pub use note::MeshNote;
pub use refusal::Refusal;
