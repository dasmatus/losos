use std::string::ToString;

use losos_page::i18n::{Locale, Messages};
use serde_json::{json, Value};

use super::Asked;
use crate::answer::Answer;
use crate::caller::Caller;

impl Asked {
    /// What an administrator by their groups gets of `me`, with no pins.
    fn of(me: &Answer) -> Asked {
        let eva = Caller::Person {
            name: "eva".to_string(),
            groups: "losos-admins".to_string(),
        };
        let pins = Answer::Json(json!({ "pins": [] }));
        Asked::read(
            &eva,
            me,
            Some(&pins),
            &Messages::from_pairs(Locale::En, &[]),
        )
    }

    fn said(me: Value) -> Asked {
        Asked::of(&Answer::Json(me))
    }
}

#[test]
fn lososds_word_counts_over_the_groups() {
    let asked = Asked::said(json!({ "name": "eva", "admin": false }));
    assert!(asked.up() && !asked.me().admin() && asked.pins().is_some());
}

#[test]
fn without_lososd_the_groups_count() {
    let down = Asked::of(&Answer::Down);
    assert!(!down.up() && down.me().admin() && down.pins().is_none());
    assert_eq!(down.me().name().as_deref(), Some("eva"));
    let failing = Asked::of(&Answer::Status(500));
    assert!(failing.up() && failing.me().admin() && failing.pins().is_none());
}

#[test]
fn whom_lososd_does_not_know_is_as_nginx_names_them() {
    let asked = Asked::said(json!({ "name": null }));
    assert!(asked.up() && asked.pins().is_none());
    assert_eq!(asked.me().name().as_deref(), Some("eva"));
}

#[test]
fn a_person_held_to_their_account_sees_no_pins() {
    let held = Asked::said(json!({ "name": "eva", "locked": ["secondFactor"] }));
    assert!(held.pins().is_none());
    let free = Asked::said(json!({ "name": "eva", "locked": [] }));
    assert!(free.pins().is_some());
}
