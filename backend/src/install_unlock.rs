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
//! Two places choose. The ISO Builder bakes a preset into the medium
//! (`LOSOS_UNLOCK`, and `LOSOS_UNLOCK_TANG` for a Tang server), and the
//! installer's boot screen asks when the preset says `ask`. A fixed preset
//! skips the screen. A flag typed on the command line outranks both, so a
//! scripted install never waits for a key.
//!
//! This module is the pure half: parsing, validation, the screen's rows and
//! the mapping to what the installer already takes. The key reading is the
//! installer's (`bin/losos-ctl.rs`).

use crate::install_screen::Row;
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
    /// A fixed way, which skips the screen. None: the screen asks.
    pub fixed: Option<Mode>,
    /// A Tang server `URL#THUMBPRINT`, offered on the screen or used when
    /// the fixed way is Tang.
    pub tang: Option<Tang>,
}

/// Read the preset from the two environment values. Empty is unset; `ask`
/// is the screen. Anything else that is not a way is refused, so a typo on
/// the builder does not silently install with the default.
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

/// The ways the screen offers, in key order 1, 2, … Tang only when the
/// medium carries a server, and Tang + edge only when it names an edge.
pub fn offered(preset: &Preset, edge: bool) -> Vec<Mode> {
    let mut modes = vec![Mode::Tpm, Mode::Keyfile];
    if preset.tang.is_some() {
        modes.push(Mode::Tang);
    }
    if edge {
        modes.push(Mode::TangEdge);
    }
    modes
}

/// The mode a pressed key picks among `offered`, or None.
pub fn from_key(key: &str, offered: &[Mode]) -> Option<Mode> {
    let n: usize = key.trim().parse().ok()?;
    n.checked_sub(1).and_then(|i| offered.get(i)).copied()
}

/// The keys the screen accepts, as a string for the key reader.
pub fn keys(offered: &[Mode]) -> String {
    (1..=offered.len()).map(|n| n.to_string()).collect()
}

fn label(mode: Mode) -> (&'static str, &'static str) {
    match mode {
        Mode::Tpm => ("TPM", "the chip releases the key; recommended"),
        Mode::Keyfile => (
            "Keyfile",
            "the key stays on the boot partition; anyone with the disk can open it",
        ),
        Mode::Tang => (
            "TPM and Tang server",
            "the chip AND your server on the network",
        ),
        Mode::TangEdge => (
            "TPM and edge",
            "the chip AND this box's edge, which can refuse a stolen box",
        ),
    }
}

/// The screen: the ways, which one is the default, and the seconds left.
pub fn menu(offered: &[Mode], default_tpm: bool, seconds_left: u64) -> Vec<Row> {
    let mut rows = vec![
        Row::Head("Choose how the installed disk is unlocked".into()),
        Row::Gap,
    ];
    for (i, mode) in offered.iter().enumerate() {
        let (name, what) = label(*mode);
        rows.push(Row::Strong(format!("{}   {name}", i + 1)));
        rows.push(Row::Muted(format!("    {what}")));
    }
    rows.push(Row::Gap);
    let default = if default_tpm { "TPM" } else { "Keyfile" };
    rows.push(Row::Muted(format!(
        "Press a number. {default} is used in {seconds_left} s, because the chip is{}.",
        if default_tpm { " here" } else { " missing" }
    )));
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    const TANG: &str = "http://192.168.1.1:7500#0123456789abcdefghijklmnopqrstuvwxyzABCDEFG";

    #[test]
    fn empty_and_ask_leave_the_screen_to_ask() {
        assert_eq!(preset(None, None).unwrap(), Preset::default());
        assert_eq!(preset(Some(" "), Some("")).unwrap(), Preset::default());
        assert_eq!(preset(Some("ask"), None).unwrap().fixed, None);
    }

    #[test]
    fn a_fixed_way_skips_the_screen_and_a_typo_is_refused() {
        assert_eq!(preset(Some("keyfile"), None).unwrap().fixed, Some(Mode::Keyfile));
        assert_eq!(preset(Some("TPM"), None).unwrap().fixed, Some(Mode::Tpm));
        assert!(preset(Some("tmp"), None).unwrap_err().contains("expected ask"));
    }

    #[test]
    fn tang_needs_a_server_and_the_server_must_be_well_formed() {
        assert!(preset(Some("tang"), None).unwrap_err().contains("LOSOS_UNLOCK_TANG"));
        assert!(preset(None, Some("not a url")).is_err());
        assert!(preset(None, Some("ftp://x#abc")).is_err());
        let p = preset(Some("tang"), Some(TANG)).unwrap();
        assert_eq!(p.fixed, Some(Mode::Tang));
        assert!(p.tang.is_some());
    }

    #[test]
    fn the_screen_offers_tang_and_edge_only_when_the_medium_has_them() {
        let none = Preset::default();
        assert_eq!(offered(&none, false), vec![Mode::Tpm, Mode::Keyfile]);
        let with = preset(None, Some(TANG)).unwrap();
        assert_eq!(
            offered(&with, true),
            vec![Mode::Tpm, Mode::Keyfile, Mode::Tang, Mode::TangEdge]
        );
        assert_eq!(
            offered(&none, true),
            vec![Mode::Tpm, Mode::Keyfile, Mode::TangEdge]
        );
    }

    #[test]
    fn keys_pick_by_position_and_nothing_else_does() {
        let o = vec![Mode::Tpm, Mode::Keyfile, Mode::TangEdge];
        assert_eq!(from_key("1", &o), Some(Mode::Tpm));
        assert_eq!(from_key("3", &o), Some(Mode::TangEdge));
        assert_eq!(from_key("4", &o), None);
        assert_eq!(from_key("0", &o), None);
        assert_eq!(from_key("x", &o), None);
        assert_eq!(keys(&o), "123");
    }

    #[test]
    fn each_way_maps_to_the_flags_the_installer_already_takes() {
        let p = preset(None, Some(TANG)).unwrap();
        assert_eq!(plan(Mode::Tpm, &p, false).unwrap().explicit_tpm, Some(true));
        assert_eq!(plan(Mode::Keyfile, &p, false).unwrap().explicit_tpm, Some(false));
        let t = plan(Mode::Tang, &p, false).unwrap();
        assert_eq!((t.explicit_tpm, t.tang.len(), t.tang_edge), (Some(true), 1, false));
        let e = plan(Mode::TangEdge, &p, true).unwrap();
        assert_eq!((e.explicit_tpm, e.tang.len(), e.tang_edge), (Some(true), 0, true));
    }

    #[test]
    fn a_way_the_medium_cannot_do_is_refused_not_downgraded() {
        let none = Preset::default();
        assert!(plan(Mode::Tang, &none, true).is_err());
        assert!(plan(Mode::TangEdge, &none, false).is_err());
    }

    #[test]
    fn the_menu_names_the_default_and_counts_down() {
        let rows = menu(&[Mode::Tpm, Mode::Keyfile], true, 27);
        let text = format!("{rows:?}");
        assert!(text.contains("1   TPM") && text.contains("2   Keyfile"), "{text}");
        assert!(text.contains("27 s"), "{text}");
        assert!(format!("{:?}", menu(&[Mode::Keyfile], false, 5)).contains("missing"));
    }
}
