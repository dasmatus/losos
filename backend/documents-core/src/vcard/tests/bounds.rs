use std::fmt::Write as _;
use std::format;
use std::string::String;
use std::vec;
use std::vec::Vec;
use std::writeln;

use super::one;
use crate::vcard::{Bound, Contact, Labelled};

#[test]
fn tags_are_tidied_deduped_and_bounded() {
    let mut c = Contact {
        name: "Eva".into(),
        tags: vec![
            "  Family  ".into(),
            "family".into(),
            String::new(),
            "Book\nclub".into(),
            "x".repeat(Bound::Tag.size() + 10),
        ],
        ..Contact::default()
    };
    assert!(c.tidy());
    let long = "x".repeat(Bound::Tag.size());
    assert_eq!(c.tags, ["Family", "Book club", long.as_str()]);
    let mut many: Vec<String> = (0..Bound::List.size() + 5)
        .map(|i| format!("t{i}"))
        .collect();
    Contact::clean_tags(&mut many);
    assert_eq!(many.len(), Bound::List.size());
}

#[test]
fn hostile_values_are_bounded() {
    let long = "x".repeat(10_000);
    let mut file = format!("BEGIN:VCARD\nVERSION:4.0\nFN:{long}\nNOTE:{long}\n");
    for i in 0..100 {
        let _ = writeln!(file, "EMAIL:a{i}@example.org");
    }
    file.push_str("EMAIL:not an address\nURL:javascript:alert(1)\nIMPP:matrix:u/Bad Name:x\nBDAY:2020-13-40\nEND:VCARD\n");
    let c = one(&file).contact;
    assert_eq!(c.name.chars().count(), Bound::Field.size());
    assert_eq!(c.note.chars().count(), Bound::Note.size());
    assert_eq!(c.emails.len(), Bound::List.size());
    assert_eq!(c.urls, [] as [Labelled; 0]);
    assert_eq!(c.matrix, "");
    assert_eq!(c.birthday, "");
}
