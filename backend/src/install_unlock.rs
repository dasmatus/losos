//! How the installed box's disk is unlocked, chosen before anything is erased.
//!
//! Four ways, the same four `losos-ctl install` has flags for:
//!
//! * **TPM**: the disk key is sealed to the TPM2 chip (the default where a
//!   chip is visible);
//! * **keyfile**: the key stays on the boot partition (`--no-tpm`);
//! * **Tang**: the TPM2 AND a Tang server on the box's network (`--tang`);
//! * **Tang + edge**: the TPM2 AND the box's own edge (`--tang-edge`).
//!
//! Nobody is asked. A flag typed on the command line decides, then a fixed
//! preset baked into the medium (`losos.installer.unlock`, passed as
//! `LOSOS_UNLOCK`, and `LOSOS_UNLOCK_TANG` for a Tang server). With neither,
//! the installer decides by itself ([`automatic`]): the edge's Tang key when
//! the medium's edge answers `/health`, unless the install is edgeless
//! (`--edgeless`), otherwise the TPM2, or the keyfile where no chip is
//! visible. The choice is written to the install log only; there is no
//! screen and no status line for it.
//!
//! This module is the pure half: parsing, validation and the mapping to
//! what the installer already takes. The probe and the logging are the
//! installer's (`bin/losos-ctl.rs`).

use crate::installer::{parse_tang, Tang};

/// A way to unlock the disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Tpm,
    Keyfile,
    Tang,
    TangEdge,
}

impl Mode {
    pub fn parse(word: &str) -> Option<Mode> {
        match word.trim().to_ascii_lowercase().as_str() {
            "tpm" => Some(Mode::Tpm),
            "keyfile" => Some(Mode::Keyfile),
            "tang" => Some(Mode::Tang),
            "tang-edge" => Some(Mode::TangEdge),
            _ => None,
        }
    }
}

/// What the medium was built with.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Preset {
    /// A fixed way. None (`ask`): the installer decides by itself.
    pub fixed: Option<Mode>,
    /// A Tang server `URL#THUMBPRINT`, used when the fixed way is Tang.
    pub tang: Option<Tang>,
}

/// Read the preset from the two environment values. Empty is unset; `ask`
/// leaves the choice to the installer. Anything else that is not a way is refused, so a typo
/// does not silently install with the default.
pub fn preset(unlock: Option<&str>, tang: Option<&str>) -> Result<Preset, String> {
    let unlock = unlock.map(str::trim).filter(|s| !s.is_empty());
    let tang = tang.map(str::trim).filter(|s| !s.is_empty());
    let fixed = match unlock {
        None | Some("ask") => None,
        Some(word) => Some(Mode::parse(word).ok_or_else(|| {
            format!("LOSOS_UNLOCK={word}: expected ask, tpm, keyfile, tang or tang-edge")
        })?),
    };
    let tang = tang.map(parse_tang).transpose()?;
    if fixed == Some(Mode::Tang) && tang.is_none() {
        return Err("LOSOS_UNLOCK=tang needs LOSOS_UNLOCK_TANG=URL#THUMBPRINT".into());
    }
    Ok(Preset { fixed, tang })
}

/// What the installer does with the choice.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Plan {
    /// `Some(true)` is `--tpm`, `Some(false)` is `--no-tpm`.
    pub explicit_tpm: Option<bool>,
    pub tang: Vec<Tang>,
    pub tang_edge: bool,
}

/// The plan for a way. `edge` says the medium names a usable edge.
pub fn plan(mode: Mode, preset: &Preset, edge: bool) -> Result<Plan, String> {
    Ok(match mode {
        Mode::Tpm => Plan {
            explicit_tpm: Some(true),
            ..Plan::default()
        },
        Mode::Keyfile => Plan {
            explicit_tpm: Some(false),
            ..Plan::default()
        },
        Mode::Tang => Plan {
            explicit_tpm: Some(true),
            tang: vec![preset
                .tang
                .clone()
                .ok_or("no Tang server was built into this medium")?],
            tang_edge: false,
        },
        Mode::TangEdge => {
            if !edge {
                return Err("this medium names no edge, so Tang + edge is not available".into());
            }
            Plan {
                explicit_tpm: Some(true),
                tang: Vec::new(),
                tang_edge: true,
            }
        }
    })
}

/// What the installer decides by itself when neither a flag nor a fixed
/// preset chose: the edge's Tang key when an edge answered its `/health`
/// probe and the install is not edgeless, otherwise nothing, which leaves
/// the installer's own default (the TPM2 where a chip is visible, else the
/// keyfile). Nobody is asked, and nothing about it goes on the screen.
/// `chip` says a TPM2 is visible: the edge's Tang key is sealed together
/// with the chip, so without one the installer's own default stays.
pub fn automatic(edgeless: bool, edge_answers: bool, chip: bool) -> Option<Mode> {
    if edge_answers && !edgeless && chip {
        Some(Mode::TangEdge)
    } else {
        None
    }
}

/// The line the install log keeps about the choice: `why` says where the
/// choice came from.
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

#[cfg(test)]
mod tests {
    use super::*;

    const TANG: &str = "http://192.168.1.1:7500#0123456789abcdefghijklmnopqrstuvwxyzABCDEFG";

    #[test]
    fn empty_and_ask_leave_the_choice_to_the_installer() {
        assert_eq!(preset(None, None).unwrap(), Preset::default());
        assert_eq!(preset(Some(" "), Some("")).unwrap(), Preset::default());
        assert_eq!(preset(Some("ask"), None).unwrap().fixed, None);
    }

    #[test]
    fn a_fixed_way_is_kept_and_a_typo_is_refused() {
        assert_eq!(
            preset(Some("keyfile"), None).unwrap().fixed,
            Some(Mode::Keyfile)
        );
        assert_eq!(preset(Some("TPM"), None).unwrap().fixed, Some(Mode::Tpm));
        assert!(preset(Some("tmp"), None)
            .unwrap_err()
            .contains("expected ask"));
    }

    #[test]
    fn tang_needs_a_server_and_the_server_must_be_well_formed() {
        assert!(preset(Some("tang"), None)
            .unwrap_err()
            .contains("LOSOS_UNLOCK_TANG"));
        assert!(preset(None, Some("not a url")).is_err());
        assert!(preset(None, Some("ftp://x#abc")).is_err());
        let p = preset(Some("tang"), Some(TANG)).unwrap();
        assert_eq!(p.fixed, Some(Mode::Tang));
        assert!(p.tang.is_some());
    }

    #[test]
    fn each_way_maps_to_the_flags_the_installer_already_takes() {
        let p = preset(None, Some(TANG)).unwrap();
        assert_eq!(plan(Mode::Tpm, &p, false).unwrap().explicit_tpm, Some(true));
        assert_eq!(
            plan(Mode::Keyfile, &p, false).unwrap().explicit_tpm,
            Some(false)
        );
        let t = plan(Mode::Tang, &p, false).unwrap();
        assert_eq!(
            (t.explicit_tpm, t.tang.len(), t.tang_edge),
            (Some(true), 1, false)
        );
        let e = plan(Mode::TangEdge, &p, true).unwrap();
        assert_eq!(
            (e.explicit_tpm, e.tang.len(), e.tang_edge),
            (Some(true), 0, true)
        );
    }

    #[test]
    fn a_way_the_medium_cannot_do_is_refused_not_downgraded() {
        let none = Preset::default();
        assert!(plan(Mode::Tang, &none, true).is_err());
        assert!(plan(Mode::TangEdge, &none, false).is_err());
    }

    #[test]
    fn auto_takes_the_edge_only_when_it_answers_and_never_when_edgeless() {
        assert_eq!(automatic(false, true, true), Some(Mode::TangEdge));
        assert_eq!(automatic(false, false, true), None);
        assert_eq!(automatic(true, true, true), None);
        assert_eq!(automatic(true, false, true), None);
        assert_eq!(automatic(false, true, false), None);
    }

    #[test]
    fn the_log_line_names_the_way_and_why() {
        assert_eq!(
            log_line(Some(Mode::TangEdge), "the edge answered /health"),
            "losos-install: disk unlock: TPM2 and the edge's Tang key (the edge answered /health)"
        );
        assert!(log_line(None, "no edge answered").contains("else the keyfile"));
    }
}
