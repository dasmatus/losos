use serde_json::json;

use crate::profiles::{Document, Kind, Page, Profile};

#[test]
fn a_version_is_never_given_out_twice() {
    let mut doc = Document::default();
    let first = doc.replace("eva", Kind::Picture, "image/png");
    assert_eq!((first.version(), first.old()), (1, None));
    let second = doc.replace("eva", Kind::Picture, "image/jpeg");
    assert_eq!((second.version(), second.old()), (2, Some(1)));
    assert!(doc.stored("eva", Kind::Picture, 1).is_none());
    assert!(doc.stored("eva", Kind::Banner, 2).is_none());
    let stored = doc.stored("eva", Kind::Picture, 2).unwrap();
    assert_eq!(
        stored.url("eva", Kind::Picture),
        "/api/profiles/eva/picture?v=2"
    );
    // Not even to someone who takes the name again.
    assert!(doc.forget("eva"));
    assert!(!doc.forget("eva"));
    assert_eq!(doc.replace("eva", Kind::Picture, "image/png").version(), 3);
}

#[test]
fn a_picture_taken_twice_goes_once() {
    let mut doc = Document::default();
    doc.replace("eva", Kind::Banner, "image/png");
    let taken = doc.take("eva", Kind::Banner);
    assert_eq!((taken.old(), taken.profile().banner()), (Some(1), &None));
    assert_eq!(doc.take("eva", Kind::Banner).old(), None);
    assert_eq!(*doc.take("oma", Kind::Banner).profile(), Profile::default());
    assert!(!doc.into_people().contains_key("oma"));
}

#[test]
fn a_file_from_before_versions_starts_at_one() {
    for old in [
        json!({"people": {"eva": {}}}),
        json!({"nextVersion": 0, "people": {}}),
    ] {
        let mut doc: Document = serde_json::from_value(old).unwrap();
        assert_eq!(doc.replace("eva", Kind::Picture, "image/png").version(), 1);
    }
}

#[test]
fn the_file_on_disk_keeps_its_shape() {
    let written = json!({
        "people": {"eva": {
            "pronouns": "she/her",
            "about": "",
            "accent": "rose",
            "picture": {"version": 4, "contentType": "image/png"},
            "banner": null,
            "page": Page::default(),
        }},
        "nextVersion": 5,
    });
    let doc: Document = serde_json::from_value(written.clone()).unwrap();
    assert_eq!(serde_json::to_value(&doc).unwrap(), written);
}
