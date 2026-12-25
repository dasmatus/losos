//! LosOS Forum and the blogs (`losos-forum`, modules/forum.nix): boards of
//! topics and live channels, and an `ActivityPub` blog per person whose
//! comments are Forum topics. Reading is open; writing needs a LosOS Login
//! person and the gate (`losos-gate`). One SQLite file ([`store`]) behind a
//! Unix socket only nginx opens, which makes `X-Losos-Forum-User` true.
#![forbid(unsafe_code)]

pub mod activitypub;
pub mod server;
pub mod store;

pub use losos_forum_core::gate::Gate;
