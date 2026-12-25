use std::string::String;
use std::vec;

use super::one;
use crate::vcard::{Address, Contact, Labelled, Name, Out, Version};

#[test]
fn categories_are_tags_and_survive_a_round_trip() {
    let card = one(concat!(
        "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Eva Nováková\r\n",
        "CATEGORIES:Family,Book club\\, 2026\r\n",
        "CATEGORIES:Work\r\nEND:VCARD\r\n"
    ));
    assert_eq!(card.contact.tags, ["Family", "Book club, 2026", "Work"]);
    let text = Out::write(
        &[Out {
            contact: &card.contact,
            uid: "u",
            updated_ms: 0,
            photo: None,
        }],
        Version::V3,
    );
    assert!(
        text.contains("CATEGORIES:Family,Book club\\, 2026,Work\r\n"),
        "{text}"
    );
    assert_eq!(one(&text).contact.tags, card.contact.tags);
}

#[test]
fn writes_what_it_reads_in_both_versions() {
    let mut c = Contact {
        name: "Eva Nováková; the one, with commas".into(),
        n: Name { family: "Nováková".into(), given: "Eva".into(), ..Name::default() },
        org: "Kitchen".into(),
        emails: vec![Labelled { value: "eva@example.org".into(), label: "work".into() }],
        phones: vec![Labelled { value: "+421900123456".into(), label: "mobile".into() }],
        addresses: vec![Address { street: "Hlavná 1".into(), locality: "Košice".into(), country: "Slovakia".into(), label: "home".into(), ..Address::default() }],
        urls: vec![Labelled { value: "https://eva.example.org".into(), label: String::new() }],
        tags: vec!["Family".into(), "Book club, 2026".into()],
        birthday: "1990-04-12".into(),
        note: "A note that is long enough to be folded across more than one line of the file, with ž and č.\nSecond line.".into(),
        matrix: "@eva:kitchenbox.local".into(),
        mesh: "eva@kitchenbox.local".into(),
        ..Contact::default()
    };
    assert!(c.tidy());
    for v in [Version::V3, Version::V4] {
        let text = Out::write(
            &[Out {
                contact: &c,
                uid: "urn:uuid:1",
                updated_ms: 1_700_000_000_000,
                photo: Some(b"jpeg"),
            }],
            v,
        );
        assert!(text.lines().all(|l| l.len() <= 76), "{text}");
        let back = one(&text);
        let mut want = c.clone();
        want.uid = "urn:uuid:1".into();
        assert_eq!(back.contact, want, "{v:?}\n{text}");
        assert_eq!(back.photo.as_deref(), Some(&b"jpeg"[..]));
    }
}

#[test]
fn a_year_less_birthday_is_left_out_of_3_0() {
    let c = Contact {
        name: "A".into(),
        birthday: "--04-12".into(),
        ..Contact::default()
    };
    let out = |v| {
        Out::write(
            &[Out {
                contact: &c,
                uid: "u",
                updated_ms: 0,
                photo: None,
            }],
            v,
        )
    };
    assert!(!out(Version::V3).contains("BDAY"));
    assert!(out(Version::V4).contains("BDAY:--0412"));
    assert_eq!(one(&out(Version::V4)).contact.birthday, "--04-12");
}
