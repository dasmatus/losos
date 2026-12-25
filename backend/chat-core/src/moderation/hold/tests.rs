use super::{Hold, Limit};
use serde_json::json;

#[test]
fn a_hold_lasts_the_minutes_given_or_until_lifted() {
    let until = |doc| Hold::parse(&doc, "mo", 100).map(|hold| hold.until);
    assert_eq!(until(json!({ "minutes": 2 })), Ok(Some(220)));
    assert_eq!(until(json!({ "minutes": null })), Ok(None));
    assert_eq!(until(json!({})), Ok(None));
    for odd in [json!(0), json!(527_041), json!("2"), json!(-1)] {
        let said = until(json!({ "minutes": odd })).unwrap_err();
        assert_eq!(said, "minutes is 1 to 527040, or null until lifted");
    }
    let hold = Hold::parse(&json!({ "reason": "a\nb" }), "mo", 1).unwrap();
    assert_eq!(
        (hold.reason.as_str(), hold.words()),
        ("a b", "until lifted: a b".into())
    );
}

#[test]
fn a_reason_is_one_short_line() {
    assert_eq!(Hold::clean_reason(" spam\nlinks "), "spam links");
    assert_eq!(
        Hold::clean_reason(&"x".repeat(900)).len(),
        Limit::Reason.value()
    );
}
