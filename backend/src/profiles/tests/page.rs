use super::super::{Part, Profiles};
use super::*;
use serde_json::json;

#[test]
fn a_page_changes_one_part_at_a_time_and_survives_a_restart() {
    let dir = assert_fs::TempDir::new().unwrap();
    let profiles = Profiles::new(dir.path().join("profiles"));
    let change = |body: Value| PageChange::parse(&body).unwrap();
    let written = json!({ "accolades": [
        { "emblem": "🥇", "title": " Longest rebuild watched ", "note": "Four hours." },
        { "emblem": "🦆", "title": "Rubber duck of the year" },
    ]});
    profiles
        .set_page("eva", change(written), || Ok(true))
        .unwrap();
    let words = json!({ "accolades": null, "words": { "title": "About the garden", "body": "Beans.\r\nMore beans." }, "showcases": ["words", "accolades"] });
    profiles
        .set_page("eva", change(words), || Ok(true))
        .unwrap();

    let page = Profiles::new(dir.path().join("profiles"))
        .get("eva")
        .unwrap()
        .page;
    assert_eq!(page.accolades.len(), 2);
    assert_eq!(page.accolades[0].title, "Longest rebuild watched");
    assert_eq!(page.words.body, "Beans.\nMore beans.");
    assert_eq!(page.showcases, [Showcase::Words, Showcase::Accolades]);
    // Someone who wrote nothing has every part on, in the usual order.
    assert_eq!(profiles.get("oma").unwrap().page, Page::default());
}

#[test]
fn a_page_says_what_it_will_not_take() {
    let dir = assert_fs::TempDir::new().unwrap();
    let profiles = Profiles::new(dir.path().join("profiles"));
    let refused = |body: Value| match PageChange::parse(&body) {
        Err(why) => why,
        Ok(change) => profiles
            .set_page("eva", change, || Ok(true))
            .unwrap_err()
            .to_string(),
    };
    let medal =
        |emblem: &str, title: &str| json!({ "accolades": [{ "emblem": emblem, "title": title }] });
    assert!(refused(medal("", "Won")).contains("one emoji"));
    assert!(refused(medal("gold", "Won")).contains("one emoji"));
    assert!(refused(medal("🥇", "  ")).contains("say what"));
    assert!(refused(medal("🥇", &"x".repeat(61))).contains("60 characters"));
    let many = vec![json!({ "emblem": "🥇", "title": "Won" }); 25];
    assert!(refused(json!({ "accolades": many })).contains("24 accolades"));
    assert!(refused(json!({ "showcases": ["words", "words"] })).contains("once"));
    assert!(refused(json!({ "showcases": ["steam"] })).contains("body must be JSON"));
    assert!(refused(json!({ "words": { "body": "x".repeat(2001) } })).contains("2000"));
    assert_eq!(profiles.get("eva").unwrap().page, Page::default());
}

#[test]
fn a_page_taken_down_loses_its_words_and_nobody_gone_gets_one() {
    let dir = assert_fs::TempDir::new().unwrap();
    let profiles = Profiles::new(dir.path().join("profiles"));
    let body = json!({ "accolades": [{ "emblem": "💩", "title": "Rude" }], "words": { "body": "Rude too" } });
    let change = PageChange::parse(&body).unwrap();
    assert!(profiles
        .set_page("eva", change.clone(), || Ok(false))
        .is_err());
    profiles.set_page("eva", change, || Ok(true)).unwrap();
    let part = Part::parse("accolades").unwrap();
    assert_eq!(part.as_str(), "accolades");
    let left = profiles.take_down("eva", part).unwrap();
    assert_eq!(left.page, Page::default());
    assert_eq!(profiles.get("eva").unwrap().page, Page::default());
    assert!(profiles.take_down("oma", part).is_ok());
}
