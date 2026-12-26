use alloc::{string::ToString, vec, vec::Vec};

use serde_json::{json, Value};

use crate::{Flaw, Offer, Offers, Place, Sort};

#[test]
fn places_count_in_utf_16_units() {
    let place = Place::new("é😀\nabc");
    assert_eq!(place.byte(3), 6);
    assert_eq!(place.units(6), 3);
    assert_eq!(place.line(6), (1, 2));
    assert_eq!(place.offset(1, 2), 6);
    assert_eq!(place.offset(0, 99), 3);
    assert_eq!(place.letter(2, 2), 8);
    assert_eq!(place.range(7, 9), 4..6);
}

#[test]
fn a_page_reads_answers_as_json() {
    let offers = Offers::new(2..4, vec![Offer::plain("one", Sort::Own)]);
    let read: Value = serde_json::from_str(&offers.json()).expect("JSON");
    let one = json!({ "name": "one", "sort": "variable", "shape": "one", "snippet": "one", "about": null });
    assert_eq!(read, json!({ "from": 2, "offers": [one] }));

    let flaws: Vec<Flaw> = vec![Flaw::warning(
        1..2,
        "a.key",
        vec![("name", "x".to_string())],
    )];
    let read: Value = serde_json::from_str(&Flaw::json(&flaws)).expect("JSON");
    assert_eq!(read[0]["holes"], json!({ "name": "x" }));
    assert_eq!(read[0]["translated"], true);
    assert_eq!(read[0]["severity"], "warning");
    let refused = Flaw::refused(1..2, "a.key", Vec::new());
    assert_eq!(refused.severity().name(), "error");
    assert!(refused.translated());
}
