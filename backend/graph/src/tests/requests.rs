//! What is taken for a request.

use crate::{Asked, Refused};

#[test]
fn a_post_is_read_as_json_only() {
    let body = br#"{ "query": "{ boxState { mode } }" }"#;
    for json in ["application/json", "application/json; charset=utf-8"] {
        assert!(Asked::from_post(Some(json), body).is_ok(), "{json}");
    }
    for other in [
        None,
        Some("text/plain"),
        Some("application/x-www-form-urlencoded"),
    ] {
        let refused = Asked::from_post(other, body).unwrap_err();
        assert_eq!((refused, refused.status()), (Refused::NotJson, 415));
    }
}

#[test]
fn a_get_only_reads() {
    let pairs = |query: &str| [("query".to_string(), query.to_string())];
    let asked = Asked::from_pairs(pairs("{ boxState { mode } }")).unwrap();
    assert!(asked.read_only().is_ok());
    let asked = Asked::from_pairs(pairs("mutation { apply(text: \"\") { mode } }")).unwrap();
    assert_eq!(asked.read_only().unwrap_err(), Refused::Writes);
    assert_eq!(Asked::from_pairs([]).unwrap_err(), Refused::Shape);
}
