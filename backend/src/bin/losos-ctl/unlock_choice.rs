//! How the disk is unlocked: a flag typed on the command line wins, then a
//! fixed preset baked into the medium, then the person installing, on the
//! installer's screen ([`menu`]), then the installer decides by itself (the
//! edge's Tang key when the medium's edge answers /health and the install
//! is not edgeless, otherwise the TPM2, or the keyfile without a chip).

#[path = "unlock_choice/menu.rs"]
mod menu;

use super::{log_only, InstallArgs};
use losos_ctl::install_unlock::{Mode, Preset};
use losos_ctl::installer::{parse_tang, EdgeKey, Tang};
use losos_ctl::installer_io::tpm_present;
pub(crate) use menu::Screen;

/// The unlock flags, as typed or as the installer picked them.
#[derive(losos_fields::Fields)]
#[fields(get(tang, tang_edge))]
pub(crate) struct UnlockChoice {
    tpm: bool,
    no_tpm: bool,
    tang: Vec<Tang>,
    /// `Some("")`: the edge the medium names.
    tang_edge: Option<String>,
}

impl UnlockChoice {
    /// The flags typed, else on the installer medium the preset, the
    /// person's answer on `screen` or the installer's own pick.
    pub(crate) fn decide(args: &InstallArgs, iso: bool, screen: Screen) -> Result<Self, String> {
        let mut choice = UnlockChoice {
            tpm: args.seal.tpm,
            no_tpm: args.seal.no_tpm,
            tang: args.tang.clone(),
            tang_edge: args.tang_edge.clone(),
        };
        let flags_given =
            choice.tpm || choice.no_tpm || !choice.tang.is_empty() || choice.tang_edge.is_some();
        if !iso || flags_given || args.emit_target.is_some() {
            return Ok(choice);
        }
        let env = |key: &str| std::env::var(key).ok();
        let mut preset = Preset::read(
            env("LOSOS_UNLOCK").as_deref(),
            env("LOSOS_UNLOCK_TANG").as_deref(),
            parse_tang,
        )?;
        let registrar = env("LOSOS_REGISTRAR_URL").unwrap_or_default();
        let edge_named = EdgeKey::address(&registrar).is_ok();
        let chip = tpm_present();
        let (mode, why) = match preset.fixed() {
            Some(Mode::TangEdge) if args.edgeless => {
                return Err("--edgeless and LOSOS_UNLOCK=tang-edge contradict each other: an edgeless box cannot seal its disk to an edge".to_string());
            }
            Some(mode) => (Some(mode), "preset on this medium"),
            None => match screen.ask(chip, edge_named && !args.edgeless) {
                Some((mode, tang)) => {
                    preset.set_tang(tang.or_else(|| preset.tang().clone()));
                    (Some(mode), "chosen on the installer's screen")
                }
                None => Self::automatic(args.edgeless, &registrar, edge_named, chip),
            },
        };
        if let Some(mode) = mode {
            let plan = preset.plan(mode, edge_named)?;
            choice.tpm = plan.explicit_tpm() == Some(true);
            choice.no_tpm = plan.explicit_tpm() == Some(false);
            choice.tang.clone_from(plan.tang());
            choice.tang_edge = plan.tang_edge().then(String::new);
        }
        log_only(&Mode::log_line(mode, why));
        Ok(choice)
    }

    /// The installer's own pick, and why.
    fn automatic(
        edgeless: bool,
        registrar: &str,
        edge_named: bool,
        chip: bool,
    ) -> (Option<Mode>, &'static str) {
        if edgeless {
            return (
                Mode::automatic(true, false, chip),
                "edgeless install, so never the edge",
            );
        }
        let answers = edge_named && chip && Self::edge_answers(registrar);
        let why = if answers {
            "the edge answered /health"
        } else if !chip {
            "no TPM2 chip, so never the edge"
        } else {
            "no edge answered"
        };
        (Mode::automatic(false, answers, chip), why)
    }

    /// Whether the edge at `url` answers `GET /health` with 2xx inside 5 s,
    /// the probe lososd uses to decide that an edge is reachable
    /// (`io_backend::edge_answers`).
    fn edge_answers(url: &str) -> bool {
        let Ok(base) = EdgeKey::address(url) else {
            return false;
        };
        std::process::Command::new("curl")
            .args([
                "--silent",
                "--fail",
                "--output",
                "/dev/null",
                "--max-time",
                "5",
                "--max-redirs",
                "0",
            ])
            .arg(format!("{base}/health"))
            .stdin(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .output()
            .is_ok_and(|out| out.status.success())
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
