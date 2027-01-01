use super::{NewImport, NewImports};
use crate::import::{About, Address, Site, Source};
use crate::records::Visibility;
use alloc::string::String;
use alloc::vec::Vec;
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
    assert_eq!(bare.address().unwrap().path(), "eva/notes");
    assert_eq!((bare.token(), bare.name()), (None, None));
    assert_eq!(bare.visibility(true).unwrap(), Visibility::Private);
}

#[test]
fn what_makes_no_sense_is_refused() {
    assert!(asked(&json!({ "address": "https://x y/a" }))
        .address()
        .is_err());
    let github = Source::new(Site::Github, &Address::parse("a/b").unwrap());
    assert!(NewImport::check_token(&github, Some("x y")).is_err());
    assert!(NewImport::check_token(&github, None).is_ok());
    assert!(asked(&json!({ "visibility": "secret" }))
        .visibility(true)
        .is_err());
    let blank = asked(&json!({ "token": " ", "name": " " }));
    assert_eq!((blank.token(), blank.name()), (None, None));
}

#[test]
fn two_of_a_group_never_get_one_name_and_private_ones_stay_private() {
    let group = Address::parse("https://gitlab.com/farm").unwrap();
    let group = Source::new(Site::Gitlab, &group);
    let all: Vec<About> = ["farm/notes", "farm/north/Notes", "farm/seeds"]
        .iter()
        .map(|path| {
            let visibility = if path.ends_with("seeds") {
                "private"
            } else {
                "public"
            };
            let record = json!({ "path_with_namespace": path, "visibility": visibility });
            About::read(&group, record).unwrap()
        })
        .collect();
    let names: Vec<String> = NewImports::names(&group, &all);
    assert_eq!(names, ["notes", "north-Notes", "seeds"]);
    let open = |at: usize| NewImports::open_to(Visibility::Public, &all[at]);
    assert_eq!(
        (open(0), open(2)),
        (Visibility::Public, Visibility::Private)
    );
    let input = json!({ "address": "x/y", "names": ["notes"] });
    let input: NewImports = serde_json::from_value(input).unwrap();
    assert!(input.wants("notes") && !input.wants("seeds"));
}
