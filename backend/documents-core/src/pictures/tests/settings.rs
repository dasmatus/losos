use std::format;
use std::string::ToString;

use serde_json::json;

use crate::pictures::{Age, Blur, Change, Document, Limit, Refused, Settings};

fn marked(age: Age) -> Settings {
    let mut settings = Settings::default();
    settings.mark(Some(age), 7);
    settings
}

#[test]
fn a_new_person_has_every_picture_blurred() {
    let settings = Document::default().settings("ana");
    assert_eq!(settings.blur(), Blur::Everyone);
    assert!(!settings.nudity_check());
    assert!(settings.details_check());
    assert_eq!(settings.render()["mayShowAll"], json!(false));
}

#[test]
fn showing_every_picture_needs_the_adult_mark() {
    let nobody = Change {
        blur: Some(Blur::Nobody),
        ..Change::default()
    };
    assert_eq!(Settings::default().apply(&nobody), Err(Refused::NotAdult));
    let mut settings = marked(Age::Adult);
    settings.apply(&nobody).unwrap();
    assert_eq!(settings.blur(), Blur::Nobody);
    // The mark taken back: the stored choice no longer counts.
    settings.mark(None, 8);
    assert_eq!(settings.blur(), Blur::Everyone);
}

#[test]
fn a_child_keeps_the_warnings_and_the_blur() {
    let mut settings = marked(Age::Child);
    let before = settings.clone();
    for refused in [
        json!({"nudityCheck": false}),
        json!({"detailsCheck": false}),
        json!({"blur": "nobody"}),
    ] {
        let change = Change::parse(&refused).unwrap();
        assert_eq!(settings.apply(&change), Err(Refused::Child));
    }
    assert_eq!(settings, before);
    assert!(settings.nudity_check() && settings.details_check());
    let strangers = Change::parse(&json!({"blur": "strangers"})).unwrap();
    settings.apply(&strangers).unwrap();
    assert_eq!(settings.blur(), Blur::Strangers);
}

#[test]
fn trusted_people_are_kept_once_and_shown_at_once() {
    let mut settings = Settings::default();
    for id in ["@bo:box.local", "eva@example.org", "@bo:box.local"] {
        settings.trust(id.to_string(), true).unwrap();
    }
    assert_eq!(settings.trusted, ["@bo:box.local", "eva@example.org"]);
    assert_eq!(
        settings.shown_because("@BO:box.local", || false),
        Some("trusted")
    );
    assert_eq!(settings.shown_because("@cy:box.local", || true), None);
    settings
        .trust("eva@example.org".to_string(), false)
        .unwrap();
    assert_eq!(settings.trusted, ["@bo:box.local"]);
}

#[test]
fn a_full_list_takes_nobody_new_and_still_lets_go() {
    let mut settings = Settings::default();
    for number in 0..Limit::Trusted.size() {
        settings.trust(format!("{number}@box.org"), true).unwrap();
    }
    assert_eq!(
        settings.trust("new@box.org".to_string(), true).unwrap_err(),
        "at most 500 people can be trusted"
    );
    // Someone already on it is no one new.
    settings.trust("0@box.org".to_string(), true).unwrap();
    assert_eq!(settings.trusted.len(), 500);
    settings.trust("0@box.org".to_string(), false).unwrap();
    settings.trust("new@box.org".to_string(), true).unwrap();
}

#[test]
fn strangers_blurs_only_people_the_box_does_not_know() {
    let settings = Settings {
        blur: Blur::Strangers,
        ..Settings::default()
    };
    let because = settings.shown_because("@bo:box.local", || true);
    assert_eq!(because, Some("known"));
    assert_eq!(settings.shown_because("@bo:else.org", || false), None);
    let everyone = Settings::default();
    assert_eq!(
        everyone.shown_because("@bo:box.local", || panic!("not asked")),
        None
    );
}

#[test]
fn a_file_from_before_the_details_warning_has_it_on() {
    let old: Settings = serde_json::from_value(json!({"blur": "strangers"})).unwrap();
    assert!(old.details_check());
    let mut settings = Settings::default();
    settings
        .apply(&Change::parse(&json!({"detailsCheck": false})).unwrap())
        .unwrap();
    assert_eq!(settings.render()["detailsCheck"], json!(false));
}
