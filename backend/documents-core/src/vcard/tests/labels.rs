use std::fmt::Write as _;
use std::string::String;
use std::vec::Vec;
use std::{format, writeln};

use crate::vcard::Parsed;

/// The labels of the phones in one card of these lines.
fn labels(lines: &str) -> Vec<String> {
    let card = format!("BEGIN:VCARD\nFN:Eva\n{lines}END:VCARD\n");
    let contact = Parsed::read(card.as_bytes())
        .cards_mut()
        .remove(0)
        .into_contact();
    contact
        .phones()
        .iter()
        .map(|tel| tel.label().clone())
        .collect()
}

#[test]
fn a_groups_first_label_counts_whatever_its_case() {
    assert_eq!(
        labels(concat!(
            "item1.TEL;TYPE=home:1\nITEM1.X-ABLabel:Boat\nitem1.X-ABLabel:Car\n",
            "item2.TEL;TYPE=voice,work:2\nTEL;TYPE=other:3\nTEL:4\n"
        )),
        ["Boat", "work", "other", ""]
    );
}

#[test]
fn many_labels_and_unmatched_groups_are_read() {
    let mut lines = String::new();
    for number in 0..50_000 {
        writeln!(lines, "a{number}.X-ABLabel:x\nb{number}.TEL:nobody").unwrap();
    }
    lines.push_str("a49999.TEL:5\n");
    assert_eq!(labels(&lines), ["x"]);
}
