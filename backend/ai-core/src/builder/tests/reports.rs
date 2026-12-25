//! What the page's try of an app found.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use serde_json::json;

use crate::builder::{Limit, TryReport};

#[test]
fn a_try_names_what_the_app_did_wrong_and_nothing_when_it_worked() {
    let tried = |shown: &[&str], kept: &[&str], errors: &[&str], press: &[&str]| {
        TryReport {
            shown: shown.iter().map(|s| (*s).to_string()).collect(),
            pressed: "Add".into(),
            kept: kept.iter().map(|s| (*s).to_string()).collect(),
            errors: errors.iter().map(|s| (*s).to_string()).collect(),
            threw_on_press: press.iter().map(|s| (*s).to_string()).collect(),
            ..TryReport::default()
        }
        .problems()
    };
    let form = ["h1: Notes", "input[text] \"Title\"", "button: Add"];
    assert_eq!(
        tried(&form, &["notes: 0 to 1"], &[], &[]),
        Vec::<String>::new()
    );
    assert!(tried(&form, &[], &[], &[])[0].contains("kept nothing"));
    let empty_choice = TryReport {
        shown: vec![
            "select \"Child\" options: Ann, Bob".into(),
            "button: Add".into(),
        ],
        pressed: "Add".into(),
        chose: vec!["Child".into()],
        kept_after_choosing: vec!["chores: 0 to 1".into()],
        ..TryReport::default()
    }
    .problems();
    assert_eq!(empty_choice.len(), 1);
    assert!(
        empty_choice[0]
            .starts_with("With \"Child\" left at its first choice, pressing \"Add\" keeps nothing"),
        "{empty_choice:?}"
    );
    // A start-up error is all that is said: nothing else was reached.
    let p = tried(&form, &[], &["x is not defined"], &[]);
    assert_eq!(p, ["When the app starts, it stops with: x is not defined"]);
    assert_eq!(
        tried(&form, &[], &[], &["boom"]),
        ["Pressing \"Add\" stops the app with: boom"]
    );
    // A timer has no field to fill in, so keeping nothing is no mistake;
    // nor is a checkbox a field.
    assert_eq!(
        tried(&["h1: Timer", "button: Add"], &[], &[], &[]),
        Vec::<String>::new()
    );
    assert_eq!(
        tried(&["input[checkbox] \"Done\"", "button: Add"], &[], &[], &[]),
        Vec::<String>::new()
    );
}

#[test]
fn a_try_report_is_cut_to_size() {
    let long = "x".repeat(500);
    let many: Vec<String> = (0..100).map(|i| format!("li: {i}")).collect();
    let (trial, r) = TryReport::parse(
        &json!({ "trial": "t1", "shown": many, "pressed": long, "errors": [1, "a\u{7}b"] }),
    )
    .unwrap();
    assert_eq!(trial, "t1");
    assert_eq!(r.shown.len(), Limit::ReportLines.value());
    assert_eq!(r.pressed.chars().count(), Limit::ReportChars.value());
    assert_eq!(r.errors, ["ab"]);
    assert!(TryReport::parse(&json!({ "shown": [] })).is_err());
}
