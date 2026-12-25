//! Domain types and their JSON encodings.
//!
//! Every shape here is a wire contract the admin UI, the VM tests and
//! `losos-ctl`'s output share: `backend/schema.json` is the specification,
//! and field order is significant.

mod edge_seen;
mod mode;
mod rebuild;
mod settings;
mod state;
mod switch;

pub use edge_seen::EdgeSeen;
pub use mode::Mode;
pub use rebuild::{Rebuild, RebuildState};
pub use settings::Settings;
pub use state::State;
pub use switch::Switch;

#[cfg(test)]
mod tests;
