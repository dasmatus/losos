//! How the disk is unlocked, decided silently: a flag typed on the command
//! line wins, then a fixed preset baked into the medium, then the
//! installer decides by itself (the edge's Tang key when the medium's edge
//! answers /health and the install is not edgeless, otherwise the TPM2, or
//! the keyfile where no chip is visible). The choice goes to the log only.

use super::{edge_answers, log_only, InstallArgs};
use losos_ctl::install_unlock;
use losos_ctl::installer::Tang;
use losos_ctl::installer_io::tpm_present;

/// The unlock flags, as typed or as the installer picked them.
pub(crate) struct UnlockChoice {
    tpm: bool,
    no_tpm: bool,
    pub(crate) tang: Vec<Tang>,
    /// `Some("")`: the edge the medium names.
    pub(crate) tang_edge: Option<String>,
}

impl UnlockChoice {
    /// The flags typed, else on the installer medium the installer's pick.
    pub(crate) fn decide(args: &InstallArgs, on_installer_iso: bool) -> Result<Self, String> {
        let mut choice = UnlockChoice {
            tpm: args.seal.tpm,
            no_tpm: args.seal.no_tpm,
            tang: args.tang.clone(),
            tang_edge: args.tang_edge.clone(),
        };
        let flags_given =
            choice.tpm || choice.no_tpm || !choice.tang.is_empty() || choice.tang_edge.is_some();
        if !on_installer_iso || flags_given || args.emit_target.is_some() {
            return Ok(choice);
        }
        let env = |key: &str| std::env::var(key).ok();
        let preset = install_unlock::preset(
            env("LOSOS_UNLOCK").as_deref(),
            env("LOSOS_UNLOCK_TANG").as_deref(),
        )?;
        let registrar = env("LOSOS_REGISTRAR_URL").unwrap_or_default();
        let edge_named = losos_ctl::installer::edge_base(&registrar).is_ok();
        let chip = tpm_present();
        let (mode, why) = match preset.fixed {
            Some(install_unlock::Mode::TangEdge) if args.edgeless => {
                return Err("--edgeless and LOSOS_UNLOCK=tang-edge contradict each other: an edgeless box cannot seal its disk to an edge".to_string());
            }
            Some(mode) => (Some(mode), "preset on this medium"),
            None if args.edgeless => (
                install_unlock::automatic(true, false, chip),
                "edgeless install, so never the edge",
            ),
            None => {
                let answers = edge_named && chip && edge_answers(&registrar);
                let why = if answers {
                    "the edge answered /health"
                } else if !chip {
                    "no TPM2 chip, so never the edge"
                } else {
                    "no edge answered"
                };
                (install_unlock::automatic(false, answers, chip), why)
            }
        };
        if let Some(mode) = mode {
            let plan = install_unlock::plan(mode, &preset, edge_named)?;
            choice.tpm = plan.explicit_tpm == Some(true);
            choice.no_tpm = plan.explicit_tpm == Some(false);
            choice.tang = plan.tang;
            choice.tang_edge = plan.tang_edge.then(String::new);
        }
        log_only(&install_unlock::log_line(mode, why));
        Ok(choice)
    }

    /// `--tpm` or `--no-tpm`, or neither.
    pub(crate) fn explicit_tpm(&self) -> Option<bool> {
        match (self.tpm, self.no_tpm) {
            (true, _) => Some(true),
            (_, true) => Some(false),
            _ => None,
        }
    }
}
