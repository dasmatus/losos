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
    assert_eq!(
        *card.contact().tags(),
        ["Family", "Book club, 2026", "Work"]
    );
    let text = Out::write(
        &[Out::build()
            .contact(card.contact())
            .uid("u")
            .updated_ms(0)
            .photo(None)
            .done()],
        Version::V3,
    );
    assert!(
        text.contains("CATEGORIES:Family,Book club\\, 2026,Work\r\n"),
        "{text}"
    );
    assert_eq!(*one(&text).contact().tags(), *card.contact().tags());
}

#[test]
fn writes_what_it_reads_in_both_versions() {
    let mut c = Contact::default()
.with_name("Eva Nováková; the one, with commas".into())
.with_n(Name::default()
.with_family("Nováková".into())
.with_given("Eva".into()))
.with_org("Kitchen".into())
.with_emails(vec![Labelled::new("eva@example.org".into(), "work".into())])
.with_phones(vec![Labelled::new("+421900123456".into(), "mobile".into())])
.with_addresses(vec![Address::default()
.with_street("Hlavná 1".into())
.with_locality("Košice".into())
.with_country("Slovakia".into())
.with_label("home".into())])
.with_urls(vec![Labelled::new("https://eva.example.org".into(), String::new())])
.with_tags(vec!["Family".into(), "Book club, 2026".into()])
.with_birthday("1990-04-12".into())
.with_note("A note that is long enough to be folded across more than one line of the file, with ž and č.\nSecond line.".into())
.with_matrix("@eva:kitchenbox.local".into())
.with_mesh("eva@kitchenbox.local".into());
    assert!(c.tidy());
    for v in [Version::V3, Version::V4] {
        let text = Out::write(
            &[Out::build()
                .contact(&c)
                .uid("urn:uuid:1")
                .updated_ms(1_700_000_000_000)
                .photo(Some(b"jpeg"))
                .done()],
            v,
        );
        assert!(text.lines().all(|l| l.len() <= 76), "{text}");
        let back = one(&text);
        let mut want = c.clone();
        want.set_uid("urn:uuid:1".into());
        assert_eq!(*back.contact(), want, "{v:?}\n{text}");
        assert_eq!(back.photo().as_deref(), Some(&b"jpeg"[..]));
    }
}

#[test]
fn a_year_less_birthday_is_left_out_of_3_0() {
    let c = Contact::default()
        .with_name("A".into())
        .with_birthday("--04-12".into());
    let out = |v| {
        Out::write(
            &[Out::build()
                .contact(&c)
                .uid("u")
                .updated_ms(0)
                .photo(None)
                .done()],
            v,
        )
    };
    assert!(!out(Version::V3).contains("BDAY"));
    assert!(out(Version::V4).contains("BDAY:--0412"));
    assert_eq!(*one(&out(Version::V4)).contact().birthday(), "--04-12");
}
