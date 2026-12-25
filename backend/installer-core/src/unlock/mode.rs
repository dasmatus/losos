//! The ways to unlock the disk.

use alloc::format;
use alloc::string::String;

/// A way to unlock the disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// The key is sealed to the TPM2 chip: the default where one is visible.
    Tpm,
    /// The key stays on the boot partition (`--no-tpm`).
    Keyfile,
    /// The TPM2 AND a Tang server on the box's network (`--tang`).
    Tang,
    /// The TPM2 AND the box's own edge (`--tang-edge`).
    TangEdge,
}

impl Mode {
    #[must_use]
    pub fn parse(word: &str) -> Option<Mode> {
        match word.trim().to_ascii_lowercase().as_str() {
            "tpm" => Some(Mode::Tpm),
            "keyfile" => Some(Mode::Keyfile),
            "tang" => Some(Mode::Tang),
            "tang-edge" => Some(Mode::TangEdge),
            _ => None,
        }
    }

    // `chip` says a TPM2 is visible: the edge's Tang key is sealed together
    // with the chip, so without one the installer's own default stays.
    /// What the installer picks when neither a flag nor a preset chose: the
    /// edge's Tang key when an edge answered its `/health` probe and the
    /// install is not edgeless. None leaves the installer's own default, the
    /// TPM2 where a chip is visible, else the keyfile.
    #[must_use]
    pub fn automatic(edgeless: bool, edge_answers: bool, chip: bool) -> Option<Mode> {
        (edge_answers && !edgeless && chip).then_some(Mode::TangEdge)
    }

    /// The line the install log keeps about the choice: `why` says where the
    /// choice came from.
    #[must_use]
    pub fn log_line(mode: Option<Mode>, why: &str) -> String {
        let way = match mode {
            Some(Mode::Tpm) => "TPM2",
            Some(Mode::Keyfile) => "keyfile",
            Some(Mode::Tang) => "TPM2 and a Tang server",
            Some(Mode::TangEdge) => "TPM2 and the edge's Tang key",
            None => "TPM2 where a chip is visible, else the keyfile",
        };
        format!("losos-install: disk unlock: {way} ({why})")
    }
}
