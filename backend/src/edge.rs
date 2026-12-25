//! Finding an edge gateway, and refusing to share storage without one. lososd
//! looks on the LAN (DNS-SD through systemd-resolved) and at an opt-in URL,
//! `losos.edgeGateway.registrarUrl`; a candidate counts once its `/health`
//! answers. The rules are `losos-edge-core`'s, the path rule
//! `losos-edge-path`'s, the sockets and subprocesses `io_backend.rs`'s.

mod this_box;
mod vetter;

pub use losos_edge_core::*;
pub use losos_edge_path::*;
pub use this_box::ThisBox;
pub use vetter::{Anchors, Vetter, Wire};
