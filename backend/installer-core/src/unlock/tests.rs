use super::{Mode, Preset};
use alloc::borrow::ToOwned;
use alloc::string::String;

/// Stands in for the installer's own parser of a Tang server.
fn server(typed: &str) -> Result<String, String> {
    typed
        .starts_with("http")
        .then(|| typed.to_owned())
        .ok_or_else(|| "not a server".to_owned())
}

fn read(unlock: Option<&str>, tang: Option<&str>) -> Result<Preset<String>, String> {
    Preset::read(unlock, tang, server)
}

fn none() -> Preset<String> {
    Preset {
        fixed: None,
        tang: None,
    }
}

#[test]
fn empty_and_ask_leave_the_choice_to_the_installer() {
    assert_eq!(read(None, None).unwrap(), none());
    assert_eq!(read(Some(" "), Some("")).unwrap(), none());
    assert_eq!(read(Some("ask"), None).unwrap().fixed, None);
}

#[test]
fn a_fixed_way_is_kept_and_a_typo_is_refused() {
    assert_eq!(
        read(Some("keyfile"), None).unwrap().fixed,
        Some(Mode::Keyfile)
    );
    assert_eq!(read(Some("TPM"), None).unwrap().fixed, Some(Mode::Tpm));
    assert!(read(Some("tmp"), None)
        .unwrap_err()
        .contains("expected ask"));
}

#[test]
fn tang_needs_a_server_and_a_refused_server_stops_the_preset() {
    assert!(read(Some("tang"), None)
        .unwrap_err()
        .contains("LOSOS_UNLOCK_TANG"));
    assert_eq!(
        read(None, Some("not a url")).unwrap_err(),
        "not a server".to_owned()
    );
    let preset = read(Some("tang"), Some(" http://tang.lan#x ")).unwrap();
    assert_eq!(preset.fixed, Some(Mode::Tang));
    assert_eq!(preset.tang.as_deref(), Some("http://tang.lan#x"));
}

#[test]
fn each_way_maps_to_the_flags_the_installer_already_takes() {
    let preset = read(None, Some("http://tang.lan#x")).unwrap();
    let flags = |mode, edge| {
        let plan = preset.plan(mode, edge).unwrap();
        (plan.explicit_tpm, plan.tang.len(), plan.tang_edge)
    };
    assert_eq!(flags(Mode::Tpm, false), (Some(true), 0, false));
    assert_eq!(flags(Mode::Keyfile, false), (Some(false), 0, false));
    assert_eq!(flags(Mode::Tang, false), (Some(true), 1, false));
    assert_eq!(flags(Mode::TangEdge, true), (Some(true), 0, true));
}

#[test]
fn a_way_the_medium_cannot_do_is_refused_not_downgraded() {
    assert!(none().plan(Mode::Tang, true).is_err());
    assert!(none().plan(Mode::TangEdge, false).is_err());
}

#[test]
fn auto_takes_the_edge_only_when_it_answers_and_never_when_edgeless() {
    assert_eq!(Mode::automatic(false, true, true), Some(Mode::TangEdge));
    assert_eq!(Mode::automatic(false, false, true), None);
    assert_eq!(Mode::automatic(true, true, true), None);
    assert_eq!(Mode::automatic(true, false, true), None);
    assert_eq!(Mode::automatic(false, true, false), None);
}

#[test]
fn the_log_line_names_the_way_and_why() {
    assert_eq!(
        Mode::log_line(Some(Mode::TangEdge), "the edge answered /health"),
        "losos-install: disk unlock: TPM2 and the edge's Tang key (the edge answered /health)"
    );
    assert!(Mode::log_line(None, "no edge answered").contains("else the keyfile"));
}
