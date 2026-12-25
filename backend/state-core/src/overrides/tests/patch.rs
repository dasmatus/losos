use super::*;
use alloc::vec;

#[test]
fn inject_bool_patches_its_own_key_only() {
    let lines: Vec<String> = vec![
        "{".into(),
        "  losos.sharingMyStorage = true;".into(),
        "  losos.sharingLocally = false;".into(),
        "}".into(),
    ];
    let out = Patch::new("sharingLocally", true).into_lines(&lines);
    assert_eq!(out[1], "  losos.sharingMyStorage = true;");
    assert_eq!(out[2], "  losos.sharingLocally = true;");
    let none: Vec<String> = vec![
        "{".into(),
        "  losos.sharingMyStorage = true;".into(),
        "}".into(),
    ];
    let out = Patch::new("sharingLocally", true).into_lines(&none);
    assert_eq!(out[2], "  losos.sharingLocally = true;");
    assert_eq!(out[3], "}");
    assert!(Overrides(&out.join("\n")).settings().sharing_locally().on());
}

#[test]
fn inject_replaces_an_existing_assignment_in_place() {
    let lines: Vec<String> = vec![
        "{".into(),
        "  losos.sharingMyStorage = true;".into(),
        "}".into(),
    ];
    let out = Patch::sharing_my_storage(false).into_lines(&lines);
    assert_eq!(out[1], "  losos.sharingMyStorage = false;");
    assert_eq!(out.len(), 3);
}

#[test]
fn inject_inserts_before_the_closing_brace_when_absent() {
    let lines: Vec<String> = vec!["{".into(), "  losos.hostName = \"x\";".into(), "}".into()];
    let out = Patch::sharing_my_storage(true).into_lines(&lines);
    assert_eq!(out[2], "  losos.sharingMyStorage = true;");
    assert_eq!(out[3], "}");
}

#[test]
fn inject_ignores_a_comment_that_only_mentions_the_option() {
    let lines: Vec<String> = vec![
        "{".into(),
        "  # losos.sharingMyStorage is set by the admin UI".into(),
        "}".into(),
    ];
    let out = Patch::sharing_my_storage(true).into_lines(&lines);
    // the comment survives untouched; the assignment is inserted separately
    assert!(out[1].starts_with("  #"));
    assert_eq!(out[2], "  losos.sharingMyStorage = true;");
}
