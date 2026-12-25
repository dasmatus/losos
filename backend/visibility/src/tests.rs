use alloc::string::ToString;

use super::Visibility;

#[test]
fn the_three_words_go_out_and_come_back() {
    for visibility in Visibility::all() {
        let wire = serde_json::to_value(visibility).expect("a word");
        assert_eq!(wire, visibility.as_str());
        let back: Visibility = serde_json::from_value(wire).expect("the same word");
        assert_eq!(back, visibility);
    }
}

#[test]
fn an_old_level_name_is_refused_in_a_sentence() {
    let refused = serde_json::from_str::<Visibility>("\"everyday\"").expect_err("not a word");
    assert!(refused
        .to_string()
        .starts_with("\"everyday\" is not a visibility: private, internal or public"));
}

#[test]
fn private_is_the_tightest() {
    let ranks = Visibility::all().map(Visibility::rank);
    assert_eq!(ranks, [0, 1, 2]);
    assert_eq!(Visibility::from_private(true), Visibility::Private);
    assert_eq!(Visibility::from_private(false), Visibility::Public);
}
