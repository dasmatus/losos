use super::*;

// ── unchanged-body detection ──

#[test]
fn unchanged_body_is_detected() {
    let opts = options();
    let s = settings();
    // set to the value already in effect / written → nothing changed.
    let plan = plan_set(&opts, &s, "gpu.enable", "false").unwrap();
    assert!(plan.unchanged(), "{}", plan.new_body);
    let plan = plan_set(&opts, &s, "cloud.trashDays", "90").unwrap();
    // not currently set in overrides.nix; adding an explicit line changes the body.
    assert!(!plan.unchanged());
    // owned already at that value.
    let plan = plan_set(&opts, &s, "hostName", "mattbox").unwrap();
    assert!(plan.unchanged());
    // unset of an unset option.
    let plan = plan_unset(&opts, &s, "cloud.trashDays").unwrap();
    assert!(plan.unchanged());
    // body_unchanged is plain equality.
    assert!(body_unchanged("a", "a"));
    assert!(!body_unchanged("a", "b"));
}

// ── list / get ──

#[test]
fn list_prints_one_line_per_non_hidden_option_with_markers_then_strays() {
    let mut opts = options();
    opts["options"][0]["set"] = json!("14");
    opts["options"][0]["current"] = json!(14);
    opts["stray"] = json!([{ "key": "ghost", "value": "1" }]);
    let lines = OptionLines::list_lines(&opts, None);
    let line = lines
        .iter()
        .find(|l| l.starts_with("losos.cloud.trashDays"))
        .unwrap();
    assert!(line.contains("= 14"), "{line}");
    assert!(line.contains("set"), "{line}");
    // careful (danger) marker.
    assert!(lines
        .iter()
        .any(|l| l.starts_with("losos.hostName") && l.contains("careful")));
    // fixed marker.
    assert!(lines
        .iter()
        .any(|l| l.starts_with("losos.tpm.enable") && l.contains("fixed")));
    // stray last.
    assert!(
        lines.last().unwrap().contains("losos.ghost = 1"),
        "{:?}",
        lines.last()
    );
    // filtered by substring.
    let lines = OptionLines::list_lines(&opts, Some("trash"));
    assert!(lines.iter().any(|l| l.starts_with("losos.cloud.trashDays")));
    assert!(!lines.iter().any(|l| l.starts_with("losos.hostName")));
}

#[test]
fn get_shows_value_default_kind_description_set_and_usage() {
    let opts = options();
    let lines = OptionLines::get_lines(&opts, "cloud.trashDays").unwrap();
    let text = lines.join("\n");
    assert!(text.contains("losos.cloud.trashDays"));
    assert!(text.contains("90"), "{text}");
    assert!(text.contains("days in trash"), "{text}");
    assert!(text.contains("int (min 1, max 365)"), "{text}");
    assert!(text.contains("losos options set cloud.trashDays"), "{text}");
    // enum choices.
    let lines = OptionLines::get_lines(&opts, "repos.site.defaultPrivate").unwrap();
    assert!(lines.join("\n").contains("last, private, public"));
    // `losos.` prefix optional.
    assert!(OptionLines::get_lines(&opts, "losos.cloud.trashDays").is_ok());
}

#[test]
fn name_normalisation_strips_the_losos_prefix() {
    assert_eq!(normalize_name("losos.cloud.trashDays"), "cloud.trashDays");
    assert_eq!(normalize_name("cloud.trashDays"), "cloud.trashDays");
}
