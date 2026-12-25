use std::collections::BTreeSet;
use std::string::String;

use serde_json::{json, Value};

use crate::profiles::{Accent, Details, Document, Limit, Profile};

fn change(doc: &mut Document, body: &Value) -> Profile {
    let details = Details::parse(body).unwrap().checked().unwrap();
    doc.change_details("eva", details)
}

#[test]
fn a_fresh_person_has_a_colour_of_their_own_and_nothing_else() {
    let shown = Profile::default().render("eva", "Eva Novak", "admin");
    assert_eq!(shown["displayName"], "Eva Novak");
    assert_eq!(shown["picture"], Value::Null);
    assert_eq!(shown["banner"], Value::Null);
    assert_eq!(shown["accentChosen"], false);
    assert_eq!(shown["accent"], Accent::of_name("eva").as_str());
    assert_eq!(shown["role"], "admin");
    // No display name falls back to the sign-in name.
    let unnamed = Profile::default().render("eva", " ", "admin");
    assert_eq!(unnamed["displayName"], "eva");
}

#[test]
fn the_colours_of_names_are_spread_over_the_palette() {
    let names = [
        "eva", "matus", "oma", "jana", "peter", "lucia", "tomas", "zuzana",
    ];
    let spread: BTreeSet<_> = names
        .iter()
        .map(|name| Accent::of_name(name).as_str())
        .collect();
    assert!(spread.len() >= 4, "{spread:?}");
}

#[test]
fn details_change_one_field_at_a_time() {
    let mut doc = Document::default();
    change(
        &mut doc,
        &json!({"pronouns": " she/her ", "accent": "rose"}),
    );
    let profile = change(&mut doc, &json!({"about": "Keeps the photos in order."}));
    assert_eq!(*profile.pronouns(), "she/her");
    assert_eq!(profile.accent(), Some(Accent::Rose));
    assert_eq!(*profile.about(), "Keeps the photos in order.");
    // null goes back to the colour of the name.
    assert_eq!(change(&mut doc, &json!({"accent": null})).accent(), None);
    assert_eq!(*doc.profile("eva").pronouns(), "she/her");
}

#[test]
fn a_null_line_is_left_as_it_was() {
    let mut doc = Document::default();
    change(&mut doc, &json!({"pronouns": "she/her", "about": "Beans."}));
    let kept = change(&mut doc, &json!({"pronouns": null, "about": "Peas."}));
    assert_eq!(
        (kept.pronouns().as_str(), kept.about().as_str()),
        ("she/her", "Peas.")
    );
}

#[test]
fn details_are_read_strictly() {
    let refused = |body: Value| -> String {
        Details::parse(&body)
            .and_then(|details| details.checked())
            .unwrap_err()
    };
    assert!(refused(json!([])).starts_with("body must be JSON"));
    assert!(refused(json!({"pronouns": 3})).starts_with("body must be JSON"));
    assert_eq!(
        refused(json!({"accent": "mauve"})),
        "mauve is not one of the colours a profile can have"
    );
    assert_eq!(
        refused(json!({"about": "x".repeat(Limit::About.size() + 1)})),
        "a few words about you are at most 160 characters"
    );
    assert_eq!(
        refused(json!({"pronouns": "she\nher"})),
        "pronouns are one line of text"
    );
}
