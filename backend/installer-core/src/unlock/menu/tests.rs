use super::*;

#[test]
fn no_chip_no_menu() {
    assert_eq!(Choices::offered(false, true), None);
}

#[test]
fn the_edge_is_offered_only_when_the_medium_names_one() {
    let without = Choices::offered(true, false).unwrap();
    assert_eq!(without.keys(), "123");
    assert!(!without.lines().iter().any(|line| line.contains("edge")));
    let with = Choices::offered(true, true).unwrap();
    assert_eq!(with.keys(), "1234");
    assert_eq!(with.pick("3"), Some(Answer::Way(Mode::Keyfile)));
    assert_eq!(with.pick("4"), Some(Answer::Way(Mode::TangEdge)));
}

#[test]
fn a_tang_server_is_never_on_the_menu() {
    for edge in [false, true] {
        let menu = Choices::offered(true, edge).unwrap();
        assert!(!menu.lines().iter().any(|line| line.contains("Tang")));
    }
}

#[test]
fn keys_name_entries_and_nothing_else() {
    let menu = Choices::offered(true, false).unwrap();
    assert_eq!(menu.pick("1"), Some(Answer::Automatic));
    assert_eq!(menu.pick(" 2\n"), Some(Answer::Way(Mode::Tpm)));
    assert_eq!(menu.pick("3"), Some(Answer::Way(Mode::Keyfile)));
    for typed in ["0", "4", "", "x", "-1"] {
        assert_eq!(menu.pick(typed), None, "{typed:?}");
    }
}

#[test]
fn the_panel_counts_down_and_says_what_automatic_does() {
    let rows = Choices::offered(true, true).unwrap().rows(12);
    assert!(rows.contains(&Row::Strong("1   Automatic".into())));
    assert!(rows.iter().any(
        |row| matches!(row, Row::Muted(text) if text.contains("Press 1 to 4") && text.contains("12 s"))
    ));
    assert!(rows.contains(&Row::Muted(
        "the TPM chip, and the edge too when it answers.".into()
    )));
}
