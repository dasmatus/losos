mod roster;

use std::string::{String, ToString};
use std::vec::Vec;
use std::{format, vec};

use super::{Matches, Neighbour, Ranked, Suggestion, Want};

fn contact(id: &str, name: &str, rank: u8, matrix: Option<&str>) -> Ranked {
    Ranked::new(
        rank,
        Suggestion::build()
            .key(format!("contact:{id}"))
            .source("contact".into())
            .name(name.into())
            .picture(None)
            .emails(vec![])
            .matrix_id(matrix.map(str::to_string))
            .mesh_address(None)
            .contact_id(Some(id.into()))
            .account(None)
            .box_name(None)
            .done(),
    )
}

fn neighbours() -> Vec<Neighbour> {
    vec![
        Neighbour::default()
            .with_name("eva".into())
            .with_matrix_id(Some("@eva:box".into())),
        Neighbour::default()
            .with_name("jan".into())
            .with_display_name("Jan".into())
            .with_matrix_id(Some("@jan:box".into()))
            .with_email(Some("jan@box.home.arpa".into())),
        Neighbour::build()
            .name("stano".into())
            .display_name("Stano".into())
            .matrix_id(Some("@stano:box".into()))
            .email(Some("stano@box.home.arpa".into()))
            .picture(Some("/p".into()))
            .account(Some("stano".into()))
            .box_name(None)
            .done(),
    ]
}

fn names(book: Matches, q: &str, want: Want) -> Vec<String> {
    book.suggest(&neighbours(), "eva", q, want, 10)
        .into_iter()
        .map(Suggestion::into_name)
        .collect()
}

#[test]
fn the_book_and_the_box_are_ranked_together_and_a_contact_shows_once() {
    let book = Matches::new(
        vec![
            contact("1", "Ján Štefan", 1, Some("@jan:box")),
            contact("2", "Stefánia", 0, None),
        ],
        vec!["@jan:box".into()],
    );
    // "st": Stefánia and Stano start with it, Ján Štefan has a word that does.
    assert_eq!(
        names(book.clone(), "st", Want::Any),
        ["Stano", "Stefánia", "Ján Štefan"]
    );
    // Jan on the box is a contact already: offered once, as the contact,
    // even when the book did not match the query.
    let none = Matches::new(vec![], vec!["@jan:box".into()]);
    assert_eq!(names(none.clone(), "", Want::Matrix), ["Stano"]);
    // The book's "On this box" view: everyone else on the box.
    assert_eq!(names(none, "", Want::Box), ["Jan", "Stano"]);
    assert_eq!(names(Matches::default(), "", Want::Mesh).len(), 0);
    let s = &Matches::default().suggest(&neighbours(), "eva", "stano", Want::Any, 10)[0];
    assert_eq!(*s.source(), "box");
    assert_eq!(*s.key(), "box:stano");
    assert_eq!(*s.emails(), ["stano@box.home.arpa"]);
}

#[test]
fn without_chat_the_box_has_no_matrix_ids_to_offer() {
    let mut people = neighbours();
    for p in &mut people {
        p.set_matrix_id(None);
    }
    let picked = |want| -> Vec<String> {
        Matches::default()
            .suggest(&people, "eva", "", want, 10)
            .into_iter()
            .map(Suggestion::into_name)
            .collect()
    };
    assert_eq!(picked(Want::Matrix), [] as [String; 0]);
    assert_eq!(picked(Want::Email), ["Jan", "Stano"]);
}

#[test]
fn every_word_for_what_a_picker_wants_reads_back() {
    for want in [
        Want::Any,
        Want::Email,
        Want::Matrix,
        Want::Mesh,
        Want::Box,
        Want::Repos,
    ] {
        assert_eq!(Want::parse(want.word()), want);
    }
}
