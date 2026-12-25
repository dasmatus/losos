//! Only a name of this box is a person.

use super::*;

impl Login {
    fn of_b() -> Self {
        Login {
            server_name: "b".into(),
        }
    }
}

#[test]
fn the_signed_in_person_is_their_matrix_id() {
    assert_eq!(
        Login::of_b().resolve(Some("eva")).unwrap().as_str(),
        "@eva:b"
    );
}

#[test]
fn nobody_named_is_unauthenticated() {
    assert_eq!(Login::of_b().resolve(None), Err(Refusal::Unauthenticated));
    assert_eq!(
        Login::of_b().resolve(Some("")),
        Err(Refusal::Unauthenticated)
    );
    assert_eq!(
        Login::of_b().resolve(Some("  ")),
        Err(Refusal::Unauthenticated)
    );
}

#[test]
fn a_name_cannot_reach_another_server_or_person() {
    for bad in [
        "eva:elsewhere",
        "@eva:b",
        "Eva",
        "e va",
        "eva\r\nx",
        &"a".repeat(300),
    ] {
        assert_eq!(
            Login::of_b().resolve(Some(bad)),
            Err(Refusal::Unauthenticated),
            "{bad}"
        );
    }
}
