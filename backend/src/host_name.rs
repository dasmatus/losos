//! The box's name on the LAN and on its edge, `losos.hostName`. What a name
//! is and when one is drawn again is `losos-state-core`'s (`host_name`).
//! The installer writes a picked one into the clone's `modules/overrides.nix`,
//! so the first boot already answers as `<name>.local`.

pub use losos_state_core::host_name::{HostName, Rename, Sighting, Verdict};

pub mod clash;
pub mod look;
