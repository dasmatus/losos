//! How the installed box's disk is unlocked, chosen before anything is
//! erased: the four ways `losos-ctl install` has flags for.

// A flag typed on the command line decides, then a fixed preset baked into
// the medium (`losos.installer.unlock`, passed as `LOSOS_UNLOCK`, and
// `LOSOS_UNLOCK_TANG` for a Tang server). With neither, and a TPM2 chip in
// the machine, the installer's screen asks (`menu`) and counts down to
// Automatic (`Mode::automatic`): the edge's Tang key when the medium's edge
// answers `/health`, unless the install is edgeless (`--edgeless`),
// otherwise the TPM2, or the keyfile where no chip is visible.
//
// This module is the pure half: parsing, validation and the mapping to what
// the installer already takes. The probe, the keys and the logging are the
// installer's (`bin/losos-ctl/unlock_choice.rs`).

pub mod menu;
mod mode;
mod preset;

pub use mode::Mode;
pub use preset::{Plan, Preset};

#[cfg(test)]
mod tests;
