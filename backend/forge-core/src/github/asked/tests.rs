use super::NewImport;
use crate::records::Visibility;
use serde_json::json;

fn asked(more: &serde_json::Value) -> NewImport {
    let mut input = json!({ "address": "https://github.com/eva/notes" });
    for (name, value) in more.as_object().unwrap() {
        input[name] = value.clone();
    }
    serde_json::from_value(input).unwrap()
}

#[test]
fn only_the_address_is_needed() {
    let bare = asked(&json!({}));
    assert_eq!(bare.source().unwrap().name(), "notes");
    assert_eq!((bare.token().unwrap(), bare.name()), (None, None));
    assert_eq!(bare.visibility(true).unwrap(), Visibility::Private);
}

#[test]
fn what_makes_no_sense_is_refused() {
    assert!(asked(&json!({ "address": "https://example.org/a/b" }))
        .source()
        .is_err());
    assert!(asked(&json!({ "token": "x y" })).token().is_err());
    assert!(asked(&json!({ "visibility": "secret" }))
        .visibility(true)
        .is_err());
    let blank = asked(&json!({ "token": " ", "name": " " }));
    assert_eq!((blank.token().unwrap(), blank.name()), (None, None));
}
