use super::*;

#[test]
fn unknown_option_name_is_refused() {
    let opts = options();
    let s = settings();
    assert!(matches!(
        plan_set(&opts, &s, "nope", "1").unwrap_err(),
        Refusal::UnknownOption { .. }
    ));
    assert!(matches!(
        plan_set(&opts, &s, "losos.nope", "1").unwrap_err(),
        Refusal::UnknownOption { .. }
    ));
    assert!(matches!(
        plan_unset(&opts, &s, "nope").unwrap_err(),
        Refusal::UnknownOption { .. }
    ));
    assert!(matches!(
        OptionLines::get_lines(&opts, "nope").unwrap_err(),
        Refusal::UnknownOption { .. }
    ));
}

#[test]
fn read_only_or_fixed_is_refused_with_who_owns_it() {
    let opts = options();
    let s = settings();
    match plan_set(&opts, &s, "tpm.enable", "false").unwrap_err() {
        Refusal::Fixed { owner, .. } => assert_eq!(owner, "installer"),
        other => panic!("expected Fixed, got {other:?}"),
    }
    assert!(matches!(
        plan_unset(&opts, &s, "tpm.enable").unwrap_err(),
        Refusal::Fixed { .. } | Refusal::UnsetOwned { .. } | Refusal::ReadOnly { .. }
    ));
    assert!(matches!(
        plan_set(&opts, &s, "readOnlyThing", "false").unwrap_err(),
        Refusal::ReadOnly { .. }
    ));
    // opaque is refused with its reason.
    match plan_set(&opts, &s, "backend.package", "x").unwrap_err() {
        Refusal::Opaque { reason, .. } => assert_eq!(reason, "package"),
        other => panic!("expected Opaque, got {other:?}"),
    }
}

#[test]
fn unavailable_options_are_refused() {
    let opts = json!({ "available": false, "options": [], "stray": [] });
    let s = settings();
    assert!(matches!(
        plan_set(&opts, &s, "cloud.trashDays", "14").unwrap_err(),
        Refusal::Unavailable
    ));
    assert!(matches!(
        plan_unset(&opts, &s, "cloud.trashDays").unwrap_err(),
        Refusal::Unavailable
    ));
    assert!(matches!(
        OptionLines::get_lines(&opts, "cloud.trashDays").unwrap_err(),
        Refusal::Unavailable
    ));
}

// ── stray lines ──

#[test]
fn stray_lines_block_set_and_unset_until_removed() {
    let mut opts = options();
    opts["stray"] = json!([{ "key": "ghost", "value": "1" }]);
    let s = settings();
    // set is refused, told to remove first.
    match plan_set(&opts, &s, "cloud.trashDays", "14").unwrap_err() {
        Refusal::StrayPresent { key } => assert_eq!(key, "ghost"),
        other => panic!("expected StrayPresent, got {other:?}"),
    }
    // unset of another key is refused...
    assert!(matches!(
        plan_unset(&opts, &s, "cloud.trashDays").unwrap_err(),
        Refusal::StrayPresent { .. }
    ));
    // ...but unset of the stray key IS allowed and removes it.
    let plan = plan_unset(&opts, &s, "ghost").unwrap();
    assert!(!plan.new_body.contains("losos.ghost"));
    assert!(plan.new_body.contains("losos.hostName = \"mattbox\";"));
    // list still prints the stray line.
    assert!(OptionLines::list_lines(&opts, None)
        .iter()
        .any(|l| l.contains("losos.ghost = 1")));
}
