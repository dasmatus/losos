use super::*;

#[test]
fn unset_on_an_owned_name_is_refused() {
    let opts = options();
    let s = settings();
    for name in OWNED_NAMES {
        assert!(
            matches!(
                plan_unset(&opts, &s, name).unwrap_err(),
                Refusal::UnsetOwned { .. }
            ),
            "{name}"
        );
    }
}

// ── set / unset ──

#[test]
fn set_adds_or_replaces_a_non_owned_line_and_unset_removes_it() {
    let opts = options();
    let s = settings();
    let plan = plan_set(&opts, &s, "cloud.trashDays", "14").unwrap();
    assert!(plan.new_body.contains("losos.cloud.trashDays = 14;"));
    assert!(!plan.unchanged());
    // owned lines kept.
    assert!(plan.new_body.contains("losos.hostName = \"mattbox\";"));
    // unset removes the line; use default, never write the default.
    let mut opts2 = opts.clone();
    opts2["options"][0]["set"] = json!("14");
    let plan = plan_unset(&opts2, &s, "cloud.trashDays").unwrap();
    assert!(!plan.new_body.contains("losos.cloud.trashDays"));
    assert!(plan.new_body.contains("losos.hostName = \"mattbox\";"));
}

#[test]
fn hidden_is_fine_to_set_but_not_listed() {
    let opts = options();
    let s = settings();
    // not in the list...
    let lines = OptionLines::list_lines(&opts, None);
    assert!(!lines.iter().any(|l| l.contains("hiddenThing")));
    assert!(!lines.iter().any(|l| l.contains("secretThing")));
    // ...but can be set.
    let plan = plan_set(&opts, &s, "hiddenThing", "true").unwrap();
    assert!(plan.new_body.contains("losos.hiddenThing = true;"));
    // a hidden option that is set still isn't listed.
    let plan = plan_set(&opts, &s, "secretThing", "y").unwrap();
    assert!(plan.new_body.contains("losos.secretThing = \"y\";"));
    assert!(!OptionLines::list_lines(&opts, None)
        .iter()
        .any(|l| l.contains("secretThing")));
}
