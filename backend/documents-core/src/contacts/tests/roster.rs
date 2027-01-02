use std::string::String;
use std::vec::Vec;
use std::{format, vec};

use super::super::{Matches, Neighbour, Roster, Want};

fn on_the_box(name: &str, shown: &str) -> Neighbour {
    Neighbour::default()
        .with_name(name.into())
        .with_display_name(shown.into())
        .with_account(Some(name.into()))
}

fn word(server: &str, people: &[Neighbour]) -> String {
    Roster::of(Some(server), people).word()
}

#[test]
fn a_paired_box_offers_its_people_beside_our_own() {
    let kitchen = word(
        "kitchenbox.local",
        &[on_the_box("eva", "Eva Kováčová"), on_the_box("matus", "")],
    );
    let mut everyone = vec![on_the_box("matus", "Matus"), on_the_box("eva", "Eva")];
    everyone.extend(Roster::heard(Some("mattbox.local"), [kitchen.as_str()]));
    let offered = |query| -> Vec<(String, Option<String>)> {
        Matches::default()
            .suggest(&everyone, "matus", query, Want::Repos, 10)
            .iter()
            .map(|one| (one.key().clone(), one.account().clone()))
            .collect()
    };
    // The caller is left out, their namesake on the other box is not.
    assert_eq!(
        offered(""),
        [
            ("box:eva".into(), Some("eva".into())),
            (
                "mesh:eva@kitchenbox.local".into(),
                Some("eva@kitchenbox.local".into())
            ),
            (
                "mesh:matus@kitchenbox.local".into(),
                Some("matus@kitchenbox.local".into())
            ),
        ]
    );
    assert_eq!(offered("kitchen").len(), 2);
    // Mail and Chat go on offering this box and the address book alone.
    let any = Matches::default().suggest(&everyone, "matus", "", Want::Any, 10);
    assert_eq!(any.len(), 1);
}

#[test]
fn a_box_speaks_only_for_its_own_people() {
    let own = word("mattbox.local", &[on_the_box("admin", "Fake")]);
    let first = word("kitchenbox.local", &[on_the_box("eva", "Eva")]);
    let second = word("kitchenbox.local", &[on_the_box("mallory", "Mallory")]);
    let heard = Roster::heard(
        Some("mattbox.local"),
        [own.as_str(), first.as_str(), second.as_str()],
    );
    let names: Vec<&str> = heard.iter().map(|one| one.name().as_str()).collect();
    assert_eq!(names, ["eva"]);
}

#[test]
fn words_that_are_no_roster_count_for_nothing() {
    let odd = [
        "",
        "{}",
        "not json",
        r#"{"server":"a b","people":[{"name":"eva"}]}"#,
        r#"{"server":"-x.local","people":[{"name":"eva"}]}"#,
        r#"{"server":"ok.local","people":[{"name":"Eva"},{"name":"a@b"},{"name":""}]}"#,
    ];
    assert!(Roster::heard(None, odd).is_empty());
    let shown =
        r#"{"server":"ok.local","people":[{"name":"eva","shown":" E\u0007va "},{"name":"eva"}]}"#;
    let heard = Roster::heard(None, [shown]);
    assert_eq!(heard.len(), 1);
    assert_eq!(*heard[0].display_name(), "Eva");
}

#[test]
fn without_chat_a_box_names_nobody() {
    let silent = Roster::of(None, &[on_the_box("eva", "Eva")]);
    assert!(Roster::heard(None, [silent.word().as_str()]).is_empty());
}

#[test]
fn a_crowd_still_fits_in_one_word() {
    let crowd: Vec<Neighbour> = (0..5000)
        .map(|n| on_the_box(&format!("person{n}"), &"ž\"".repeat(90)))
        .collect();
    let said = word("big.local", &crowd);
    assert!(said.len() < 64 * 1024, "{}", said.len());
    assert!(Roster::heard(None, [said.as_str()]).len() > 100);
}
