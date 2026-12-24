//! What a box and a local edge ask of an edge, over its GraphQL where it has
//! one and on the old routes where it has none. The edges here are stubs that
//! keep every call; `real.rs` asks a real registrar through a pass-through.

pub mod common;

#[path = "edge_over_graphql/announcing.rs"]
mod announcing;
#[path = "edge_over_graphql/boxes.rs"]
mod boxes;
#[path = "edge_over_graphql/broken.rs"]
mod broken;
#[path = "edge_over_graphql/every_key.rs"]
mod every_key;
#[path = "edge_over_graphql/mesh.rs"]
mod mesh;
#[path = "edge_over_graphql/passing.rs"]
mod passing;
#[path = "edge_over_graphql/real.rs"]
mod real;
#[path = "edge_over_graphql/refusals.rs"]
mod refusals;
#[path = "edge_over_graphql/stub.rs"]
mod stub;
