use super::Ref;
use alloc::vec;

struct Sample;

impl Sample {
    fn at(name: &str, sha: &str) -> Ref {
        Ref {
            name: name.into(),
            sha: sha.into(),
        }
    }
}

#[test]
fn ref_changes_name_every_move() {
    let before = [
        Sample::at("refs/heads/main", "a"),
        Sample::at("refs/heads/old", "b"),
    ];
    let after = [
        Sample::at("refs/heads/main", "c"),
        Sample::at("refs/heads/new", "d"),
    ];
    let zero = "0".repeat(40);
    assert_eq!(
        Ref::changes(&before, &after),
        vec![
            ("refs/heads/main".into(), "a".into(), "c".into()),
            ("refs/heads/new".into(), zero.clone(), "d".into()),
            ("refs/heads/old".into(), "b".into(), zero),
        ]
    );
    assert_eq!(Ref::changes(&before, &before).len(), 0);
}

#[test]
fn a_list_of_refs_is_read_line_by_line() {
    assert_eq!(
        Ref::parse_list("aa refs/heads/main\nbb refs/tags/v1\n"),
        [
            Sample::at("refs/heads/main", "aa"),
            Sample::at("refs/tags/v1", "bb")
        ]
    );
    assert_eq!(Ref::parse_list("").len(), 0);
}
