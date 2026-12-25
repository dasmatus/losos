use super::*;
use serde_json::json;

fn owner(admin: bool, named: &str) -> String {
    let body = json!({ "slug": "gardener", "display": "Gardener", "clearance": "internal", "owner": named });
    let next = serde_json::from_value(body).unwrap();
    Saving::of("eva".into(), admin, next).next.owner().clone()
}

#[test]
fn an_owner_left_out_is_the_person_or_the_box() {
    assert_eq!(owner(false, ""), "eva");
    assert_eq!(owner(true, ""), crate::tag::TagName::Everyone.text());
    assert_eq!(owner(true, "adam"), "adam");
}
