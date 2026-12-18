use super::*;

fn tang() -> &'static str {
    "http://192.168.1.1:7500#0123456789abcdefghijklmnopqrstuvwxyzABCDEFG"
}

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
    let p = preset(Some("tang"), Some(tang())).unwrap();
    assert_eq!(p.fixed, Some(Mode::Tang));
    assert!(p.tang.is_some());
}

#[test]
fn each_way_maps_to_the_flags_the_installer_already_takes() {
    let p = preset(None, Some(tang())).unwrap();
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
