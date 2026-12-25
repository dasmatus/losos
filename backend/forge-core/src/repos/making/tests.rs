use super::*;
use crate::accounts::sample::Sample;

#[test]
fn a_new_repository_is_read_by_whom_the_box_says_unless_asked() {
    let mine: NewRepo = serde_json::from_str(r#"{"name":"garden"}"#).unwrap();
    assert_eq!(mine.visibility(true), Ok(Visibility::Private));
    assert_eq!(mine.visibility(false), Ok(Visibility::Public));
    assert_eq!((mine.branch(), mine.auto_init), ("main", false));
    let ensured = |text| serde_json::from_str::<EnsureRepo>(text).unwrap();
    assert_eq!(ensured("{}").visibility(), Ok(Visibility::Private));
    assert_eq!(ensured("{}").branch(), "main");
    let open = ensured(r#"{"visibility":"internal","default_branch":"trunk"}"#);
    assert_eq!(open.visibility(), Ok(Visibility::Internal));
    assert_eq!(open.branch(), "trunk");
}

#[test]
fn the_first_commit_says_what_the_repository_is() {
    assert_eq!(FirstCommit::readme("garden", ""), "# garden\n");
    assert_eq!(
        FirstCommit::readme("garden", "Beans."),
        "# garden\n\nBeans.\n"
    );
    let mut eva = Sample::user(2, "Eva");
    let plain = FirstCommit::by(&eva);
    assert_eq!(
        (&**plain.name(), &**plain.email()),
        ("Eva", "Eva@localhost")
    );
    eva.set_full_name("Eva Novak".into());
    eva.set_email("eva@example.org".into());
    let full = FirstCommit::by(&eva);
    assert_eq!(
        (&**full.name(), &**full.email()),
        ("Eva Novak", "eva@example.org")
    );
}
