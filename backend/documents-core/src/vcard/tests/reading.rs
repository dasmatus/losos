use base64::Engine;
use std::format;
use std::vec::Vec;

use super::one;
use crate::vcard::{Labelled, Parsed};

#[test]
fn reads_a_vcard_4() {
    let c = one(concat!(
        "BEGIN:VCARD\r\nVERSION:4.0\r\nFN:Eva Nováková\r\nN:Nováková;Eva;;;\r\n",
        "EMAIL;TYPE=work:eva@example.org\r\nTEL;VALUE=uri;TYPE=\"cell,voice\":tel:+421-900-123-456\r\n",
        "ADR;TYPE=home:;;Hlavná 1;Košice;;040 01;Slovakia\r\n",
        "BDAY:--0412\r\nIMPP;PREF=1:matrix:u/eva:kitchenbox.local\r\n",
        "NOTE:Line one\\nLine two\\, with a comma\r\n",
        "UID:urn:uuid:4fbe8971-0bc3-424c-9c26-36c3e1eff6b1\r\nEND:VCARD\r\n"
    ))
    .contact;
    assert_eq!(c.name, "Eva Nováková");
    assert_eq!(c.n.given, "Eva");
    assert_eq!(
        c.emails[0],
        Labelled {
            value: "eva@example.org".into(),
            label: "work".into()
        }
    );
    assert_eq!(
        c.phones[0],
        Labelled {
            value: "+421-900-123-456".into(),
            label: "mobile".into()
        }
    );
    assert_eq!(c.addresses[0].locality, "Košice");
    assert_eq!(c.addresses[0].street, "Hlavná 1");
    assert_eq!(c.birthday, "--04-12");
    assert_eq!(c.matrix, "@eva:kitchenbox.local");
    assert_eq!(c.note, "Line one\nLine two, with a comma");
    assert_eq!(c.uid, "urn:uuid:4fbe8971-0bc3-424c-9c26-36c3e1eff6b1");
}

#[test]
fn reads_a_vcard_3_with_folding_groups_and_a_photo() {
    let jpeg = base64::engine::general_purpose::STANDARD.encode(b"\xFF\xD8\xFFpicture");
    let file = format!(
        concat!(
            "BEGIN:VCARD\nVERSION:3.0\nN:Doe;John;Q.;Dr.;Jr.\nFN:Dr. John Q. Doe Jr.\n",
            "ORG:Example Ltd.;Sales\nTITLE:Seller\n",
            "item1.EMAIL;type=INTERNET;type=pref:john@exa\n mple.com\nitem1.X-ABLabel:_$!<Other>!$_\n",
            "item2.TEL:+1 555 0100\nitem2.X-ABLabel:Boat\n",
            "TEL;TYPE=HOME,VOICE:+1 555 0101\n",
            "BDAY;VALUE=date:1980-02-29\nURL:https://matrix.to/#/@john:example.com\n",
            "PHOTO;ENCODING=b;TYPE=JPEG:{}\nEND:VCARD\n"
        ),
        jpeg
    );
    let card = one(&file);
    let c = card.contact;
    assert_eq!(c.name, "Dr. John Q. Doe Jr.");
    assert_eq!(c.org, "Example Ltd., Sales");
    assert_eq!(
        c.emails[0],
        Labelled {
            value: "john@example.com".into(),
            label: "other".into()
        }
    );
    assert_eq!(
        c.phones[0],
        Labelled {
            value: "+1 555 0100".into(),
            label: "Boat".into()
        }
    );
    assert_eq!(c.phones[1].label, "home");
    assert_eq!(c.birthday, "1980-02-29");
    assert_eq!(c.matrix, "@john:example.com");
    assert_eq!(c.urls, [] as [Labelled; 0]);
    assert_eq!(card.photo.as_deref(), Some(&b"\xFF\xD8\xFFpicture"[..]));
}

#[test]
fn reads_vcard_2_1_quoted_printable_and_bare_types() {
    let c = one(concat!(
        "BEGIN:VCARD\r\nVERSION:2.1\r\n",
        "N;CHARSET=UTF-8;ENCODING=QUOTED-PRINTABLE:=C5=A0tefan;J=C3=A1n;;;\r\n",
        "FN;CHARSET=UTF-8;ENCODING=QUOTED-PRINTABLE:J=C3=A1n =C5=A0te=\r\nfan\r\n",
        "TEL;CELL;PREF:0900111222\r\nEMAIL;HOME:jan@example.sk\r\nEND:VCARD\r\n"
    ))
    .contact;
    assert_eq!(c.name, "Ján Štefan");
    assert_eq!(c.n.family, "Štefan");
    assert_eq!(c.phones[0].label, "mobile");
    assert_eq!(c.emails[0].label, "home");
}

#[test]
fn many_cards_in_one_file_and_empty_ones_are_counted() {
    let file = concat!(
        "BEGIN:VCARD\nVERSION:3.0\nFN:One\nEND:VCARD\n",
        "BEGIN:VCARD\nVERSION:3.0\nN:;;;;\nEND:VCARD\n",
        "BEGIN:VCARD\nVERSION:4.0\nEMAIL:three@example.org\nEND:VCARD\n",
        "BEGIN:VCARD\nVERSION:2.1\nFN:Four\nAGENT:\nBEGIN:VCARD\nFN:Agent\nEND:VCARD\nEND:VCARD\n",
    );
    let p = Parsed::read(file.as_bytes());
    let names: Vec<_> = p.cards.iter().map(|c| c.contact.name.as_str()).collect();
    assert_eq!(names, ["One", "three@example.org", "Four"]);
    assert_eq!(p.skipped, 1);
}
